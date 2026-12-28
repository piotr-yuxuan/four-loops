# The hook

The hook is the command `four-loops hook claude`, by which four-loops answers Claude Code as an agent works. For each event it reads one
JSON object on standard input, and gives [one on standard output](#the-answer) or nothing.

```mermaid
sequenceDiagram
  participant Claude as Claude Code
  participant Hook as The hook
  actor Owner as The owner
  Claude->>Hook: PreToolUse: an edit or a shell command
  Hook-->>Claude: refused if it is the owner's to do
  Claude->>Hook: PostToolUse: the edit is made
  Hook-->>Claude: what the words of a new name mean here
  Claude->>Hook: PreToolUse: a dialog on a question
  Hook->>Owner: the case and its two endings
  Owner-->>Hook: PostToolUse: what they pick
  Hook-->>Claude: the answer is kept
  Claude->>Hook: SubagentStart: Explore or Plan
  Hook-->>Claude: the page of concepts
  Claude->>Hook: Stop, SubagentStop: the turn ends
  Hook-->>Claude: asked once about each name that stands
```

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

| To | The hook reads, beside the event |
|---|---|
| refuse an edit or a shell command | `four-loops.toml` alone |
| tell what a name means | the file that was edited too and, only when the edit added a name, the entries |
| put a question in a dialog, and keep its answer | the settings, the entries and the questions |
| give the page to a subagent | the settings, and the file that holds the page |
| ask at the end of a turn | [the journal](journal.md), and the files that this names |

It never starts Java or git.

## What an editing tool is refused

The file is the `tool_input.file_path` of an `Edit` or of a `Write`. `NotebookEdit` takes a notebook alone, which is never one
of the files below, and the hook says nothing of it.

| File | Decision |
|---|---|
| a `CONCEPT.md` or a `CONCEPT.als` in any folder below the folder `concepts` of [the settings](settings.md#which-folders-are-concepts), but not in that one itself | refused: the reason names the proposal to write in its place, such as `src/order/CONCEPT.proposed.md`, and the command by which the owner accepts it |
| anything in a folder `.four-loops/` | refused: four-loops alone writes there; the reason names `four-loops question`, which asks a question, and withdraws one to be asked anew |
| anything else: a proposal, a `CONCEPT.md` elsewhere, the code | not refused |

The file's name and its place decide, whether the file exists or not. A link is not followed; but one that stands
under either name in the folder `concepts` itself is refused, since it may lead to an entry.

### Beside the deny rules

The settings that [`four-loops init`](template.md#claudesettingsjson) writes name the same files in Claude Code's own
deny rules:

| | The deny rules | The hook |
|---|---|---|
| Where `four-loops` is not installed | hold | does not run |
| An entry or claims in a folder right below `concepts`, as `src/basket/CONCEPT.md` | guarded | guarded |
| Those that lie deeper, as `src/groceries/basket/CONCEPT.md` | not guarded | guarded |
| Shell commands | those in which Claude Code sees a file written: redirections, `tee`, `rm`, `mv`, `cp`, `touch` and `sed` | [those below](#what-a-shell-command-is-refused) |

On `Edit` and `Write`, Claude Code applies such a rule before it asks any hook. In such a project an agent therefore sees Claude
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

Which words name one of the owner's files:

- **A whole path, from `/`**, does as [an edited file does](#what-an-editing-tool-is-refused),
  by its place in its own project, unless it holds one of `*` `?` `[` `{` `$`, which the shell replaces. So does a `CONCEPT.md` or a
  `CONCEPT.als` in the folder `concepts` itself, which only an editing tool may write: from there `mv` takes it into a
  concept's folder.
- **Any other word** names a file from a folder that the hook does not know, as in
  `cd src/order && echo x > CONCEPT.md`. So its place does not count: it is one of the owner's files when its last part is
  `CONCEPT.md` or `CONCEPT.als`, or when one of its parts is `.four-loops`.

The reason says what to do instead. For an entry or its claims, it names the proposals to write beside them, and `four-loops
accept`, which the owner runs. For what lies in `.four-loops/`, it names `four-loops question`, as above, and says how to get a copy
of the project to try something in: commit, then `git clone`, which brings all that git holds of that folder.

`four-loops accept`, `four-loops decline` and `four-loops journal mark` are refused too: they are the owner's. Every command that
only reads is silent.

The words of a command are evidence, not prevention. The hook does not see:

- a command inside another, such as the argument of `bash -c` or what stands in backticks;
- a folder that holds an entry, as in `rm -r src/order`;
- a file copied into such a folder, as in `cp draft/CONCEPT.md src/order`, or moved there by its whole path, as in
  `mv /tmp/CONCEPT.md src/order`;
- a script.

`four-loops check` finds what it misses: an entry changed in any way awaits the owner.

## A question that an agent puts

`AskUserQuestion` is Claude's dialog of choices. In a call of it, a question whose text could be [the id of a
question](questions.md#what-is-asked), such as `order-paid-once`, names a question of four-loops. Before the dialog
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
still stands is [asked about](advice.md#at-the-end-of-a-turn), once: mend the name, or say why it stays. Claude Code then lets
the agent go on with that request. For a subagent it ends with `Then give your whole report again, in the form that you were asked
for.`, since only its last message reaches whoever started it.

**An agent that gives its answer by a call** is asked before that call (`PreToolUse`, with its `session_id` and its `agent_id`), since
whatever holds it at its end comes once its answer is given. The call is refused with the same request as its reason, and the next one goes
through. Two tools are such calls:

- `StructuredOutput`, for an agent that is to answer in a form, such as
  one of a workflow with a schema, or a session under `claude -p --json-schema`;
- `SubagentHandback`, by which a subagent hands in its report in auto mode.

`stop_hook_active` is not read: it is true when any hook has kept the agent at work, which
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

- **When `four-loops.toml` does not read**, no edit and no shell command is refused, so that it can be mended: each goes
  through, with one line of context that names the problem. A turn then ends in silence.
- **An input that is no JSON, or an argument that the command does not know**, exits with status 1, the reason on standard error
  and nothing on standard output: Claude Code goes on.
- **The hook never exits with status 2**, which Claude Code takes for a refusal.
