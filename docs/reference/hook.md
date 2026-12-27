# The hook

`four-loops hook claude` answers Claude Code's hooks. Before an agent changes a file, it refuses the change of an
[entry](entry.md), of its [claims](claims.md) or of what four-loops keeps, since only the owner
[accepts](acceptance.md) a meaning. Once an edit has added a name, it tells the agent [what the words of that name
mean here](advice.md), and at the end of its turn it asks about the names that still stand. It gives the project's
page of concepts to the subagents that start without it. When an agent puts a question of the project to the owner, it
puts it in the question's own words, and keeps what they answer. It reads one JSON object on standard input. To refuse
an edit or a shell command, it reads that and `four-loops.toml` alone. To tell, it also reads the file that was edited
and, only when the edit added a name, the entries. At the end of a turn it reads [the journal](journal.md) and the
files that this names. For a dialog, it reads the settings, the entries and the questions. It never starts Java or
git.

## The events

| `hook_event_name` | Fields read | Answer |
|---|---|---|
| `PreToolUse` | `tool_name`, `tool_input`, `cwd` | a refusal, [of an edit](#what-an-editing-tool-is-refused), [of a shell command](#what-a-shell-command-is-refused) or [of the call by which an agent answers](#the-end-of-a-turn); [a question](#a-question-that-an-agent-puts); or silence |
| `PostToolUse` | `tool_name`, `tool_input.file_path`, `tool_response.originalFile`, `cwd` | a context ([below](#what-an-editing-tool-is-told)), or silence |
| `PostToolUse` of `AskUserQuestion` | `tool_input.questions`, `tool_response.answers`, `session_id`, `cwd` | a notice or a context ([below](#a-question-that-an-agent-puts)), or silence |
| `SubagentStart` | `agent_type`, `cwd` | the page, for `Explore` and `Plan` ([below](#the-page-that-a-subagent-is-given)) |
| `Stop` | `session_id`, `cwd` | a request, which keeps the agent at work ([below](#the-end-of-a-turn)), or silence |
| `SubagentStop` | `session_id`, `agent_id`, `cwd` | the same, for the subagent |
| any other, `SessionStart` among them | none | silence |

The project is that of the edited file or, for a shell command, a dialog and a subagent, that of `cwd`, the
process's own folder when it is absent ([where the project is](settings.md#where-the-project-is)). `PostToolUse` also reads
`session_id` and `agent_id`, for [the journal](journal.md): it keeps each remark that is told.
In a folder that is in no project of four-loops, every answer is silence.

## What an editing tool is refused

The file is the `tool_input.file_path` of an `Edit` or of a `Write`. `NotebookEdit` takes a notebook alone, which is never one
of the files below, and the hook says nothing of it.

| File | Decision |
|---|---|
| a `CONCEPT.md` or a `CONCEPT.als` in any folder below the folder `concepts` of [the settings](settings.md#which-folders-are-concepts), but not in that one itself | refused: the reason names the proposal to write in its place, such as `src/run/CONCEPT.proposed.md`, and the command by which the owner accepts it |
| anything in a folder `.four-loops/` | refused: four-loops alone writes there; the reason names `four-loops question`, which asks a question, and withdraws one to be asked anew |
| anything else: a proposal, a `CONCEPT.md` elsewhere, the code | not refused |

The file's name and its place decide, whether the file exists or not. A link is not followed; but one that stands
under either name in the folder `concepts` itself is refused, since it may lead to an entry.

### Beside the deny rules

The settings that [`four-loops init`](template.md#claudesettingsjson) writes name the same files in Claude Code's own
deny rules, which hold even where `four-loops` is not installed. Two things differ. An entry or claims that do not lie
in a folder right below `concepts`, as `src/photos/album/CONCEPT.md`, are guarded by the hook alone. And the rules also hold for
the shell commands in which Claude Code sees a file written: redirections, `tee`, `rm`, `mv`, `cp`, `touch` and `sed`. On
`Edit` and `Write`, Claude Code applies such a rule before it asks any hook. In such a project an agent therefore sees Claude
Code's own words, and not the reason above:

```text
File is in a directory that is denied by your permission settings.
```

[The page](page.md) tells it what to do then: write the whole new text to `CONCEPT.proposed.md`, or
`CONCEPT.proposed.als`, in the same folder, and ask the owner to run `four-loops accept <concept>`. The hook's own reason
reaches an agent in a shell command, and in a project whose settings lack the rules.

Claude Code reads a project's `.claude/settings.json` only in a session that starts in the folder that holds it. In a
session that starts above or below that folder, neither the rules nor the hook refuse anything, and `four-loops check`
finds the edit.

## What an editing tool is told

An `Edit` or a `Write` may add a name to a source. Once it is made, the answer is [the advice on that
name](advice.md#a-remark-on-a-name): at most three remarks on the words that a concept owns or avoids, and the entries nearest
to a new type. It is a context, which decides nothing, and which the agent reads beside the result of its edit. Of an edit that
was refused, by the hook, by Claude Code or by the owner, nothing is told: Claude Code then sends no `PostToolUse`.

The names added are those that the file holds now and did not hold before. The text before is `tool_response.originalFile`.
Where that is `null` or empty, the file held nothing, and its own name counts as added too. Claude Code also gives `null` for a
file of more than some 10 megabytes, whose names then all count as added.

The answer is silence without `tool_response.originalFile`, for a file that is [no source of the
project](advice.md#which-names-are-read), for a test, for a file that cannot be read, and where nothing is to be said.

## What a shell command is refused

The hook reads the `command` of the tool `Bash` as its simple commands, which `&&`, `||`, `;`, `|`, `&`,
parentheses and new lines part. Single and double quotes, and backslashes, are honoured; comments and the
bodies of heredocs are left out. A command is refused when it writes one of the owner's files:

| Command | Refused when one of the owner's files is |
|---|---|
| any, with `>`, `>>`, <code>>&#124;</code>, `&>`, `&>>` or `>&` | what the redirection writes |
| `tee`, `rm`, `mv`, `touch`, `truncate` | an argument |
| `cp`, `install`, `ln` | the last argument that is no option |
| `mv`, `cp`, `install`, `ln`, with `-t` or `--target-directory` | an argument, by its last part alone |
| `sed` and `perl`, with `-i` or `--in-place` | an argument |
| `git checkout`, `git restore`, `git mv`, `git rm` | an argument, or the folder that `-C` or `--work-tree` names; but for `git restore --staged` without `--worktree`, which leaves the file as it is |

A word that is a whole path, from `/`, is one of the owner's files as [an edited file is](#what-an-editing-tool-is-refused),
by its place in its own project, unless it holds one of `*` `?` `[` `{` `$`, which the shell replaces. So is a `CONCEPT.md` or a
`CONCEPT.als` in the folder `concepts` itself, which only an editing tool may write: from there `mv` takes it into a
concept's folder. Any other word names a file from a folder that the hook does not know, as in `cd src/run && echo x >
CONCEPT.md`. So its place does not count: it is one of the owner's files when its last part is
`CONCEPT.md` or `CONCEPT.als`, or when one of its parts is `.four-loops`.

The reason says what to do instead. For an entry or its claims, it names the proposals to write beside them, and `four-loops
accept`, which the owner runs. For what lies in `.four-loops/`, it names `four-loops question`, as above, and says how to get a copy
of the project to try something in: commit, then `git clone`, which brings all that git holds of that folder.

`four-loops accept`, `four-loops decline` and `four-loops journal mark` are refused too: they are the owner's. Every command that
only reads is silent.

The words of a command are evidence, not prevention. The hook does not read a command inside another,
such as the argument of `bash -c` or what stands in backticks, a folder that holds an entry, as in `rm -r
src/run`, a file copied or moved into such a folder, as in `cp draft/CONCEPT.md src/run`, nor a script. `four-loops
check` finds what it misses: an entry changed in any way awaits the owner.

## A question that an agent puts

`AskUserQuestion` is Claude's dialog of choices. In a call of it, a question whose text could be [the id of a
question](questions.md#what-is-asked), such as `run-ends-once`, names a question of four-loops. Before the dialog
opens (`PreToolUse`), the call becomes that question alone, [in the words of its
file](questions.md#in-claudes-dialog): nothing else of what the agent sent is left. Or it is refused, and the reason
says which of these it is:

- other questions stand beside it: each is put in a dialog of its own;
- the project, whose folder is named, has no question of that name; `four-loops question show` lists those that wait for the
  owner;
- the question's file does not read, or the project does not.

Each of the last two also says that one word alone names a question of four-loops, so that an agent writes one of its own as a
sentence.

Once the owner has replied (`PostToolUse`), [their answer is kept](questions.md#in-claudes-dialog). When they decline
the dialog, Claude Code sends no `PostToolUse`.

A call in which no text could be an id is the agent's own, and the hook says nothing of it, before or after.

## The page that a subagent is given

Claude Code starts `Explore` and `Plan` without the project's instructions. For these two, the answer is the text
of `AGENTS.md`, at the project's root, or of [the file that the settings name](page.md#in-another-file), between the line that begins with `<!-- four-loops:page` and the line
`<!-- /four-loops:page -->`, as it stands. Claude Code cuts a context of more than 10,000 characters: where
the page is longer than 9,900, the answer says in which file to read it. Without the file or without both markers, the answer is
silence.

## The end of a turn

When the agent ends its turn (`Stop`), or a subagent its own (`SubagentStop`), each remark that it was given and that
still stands is [asked about](advice.md#at-the-end-of-a-turn): mend the name, or say why it stays. Claude Code then lets
the agent go on with that request. For a subagent it ends with `Then give your whole report again, in the form that you were asked
for.`, since only its last message reaches whoever started it.

Some agents give their answer by a call, and end with it: `StructuredOutput`, for an agent that is to answer in a form, such as
one of a workflow with a schema, or a session under `claude -p --json-schema`; and `SubagentHandback`, by which a
subagent hands in its report in auto mode. Whatever holds such an agent at its end comes too late, since its answer is then
given. It is therefore asked before that call (`PreToolUse`, with its `session_id` and its `agent_id`): the call is refused with
the same request as its reason, and the next one goes through.

A remark is asked about once. `stop_hook_active` is not read: it is true when any hook has kept the agent at work, which
says nothing of this one. The journal says what was asked: when it cannot be written, or when the project has none, the
answer is silence, and the turn ends.

## The answer

Every answer exits with status 0.

| Answer | Standard output |
|---|---|
| refusal | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"four-loops: <reason>"}}` |
| context | `{"hookSpecificOutput":{"hookEventName":"<the event>","additionalContext":"four-loops: <text>"}}`, which decides nothing: Claude Code's own permissions apply |
| question | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"ask","updatedInput":{"questions":[<the question>]}}}` |
| notice | `{"systemMessage":"four-loops: <text for the owner>","hookSpecificOutput":{"hookEventName":"PostToolUse","additionalContext":"four-loops: <text for the agent>"}}` |
| request | `{"decision":"block","reason":"four-loops: <text>"}` |
| silence | nothing |

When `four-loops.toml` does not read, no edit and no shell command is refused, so that it can be mended: each goes
through, with one line of context that names the problem. A turn then ends in silence.

An input that is no JSON, or an argument that the command does not know, exits with status 1, the reason on standard error
and nothing on standard output: Claude Code goes on. The hook never exits with status 2, which Claude Code
takes for a refusal.
