# The hook

`four-loops hook claude` implements Claude Code's command hook for the `PreToolUse` event. It
reads one JSON object on standard input, decides from the edit, the file as it is and the
store's vocabulary, and answers on standard output. It never starts a JVM. Inputs for other
events are answered with silence.

## Input

The fields it reads, as Claude Code writes them:

| `tool_name` | `tool_input` fields read |
|---|---|
| `Edit` | `file_path`, `old_string`, `new_string`, `replace_all` |
| `MultiEdit` | `file_path`, `edits` (each with the three fields above) |
| `Write` | `file_path`, `content` |
| `Bash` | `command` |

The store is the nearest `.concepts/` at or above the edited file, or above `cwd` for a shell
command. A file in no project with a store, and any other tool, get silence.

## Output

Every decision exits with status 0, and:

| Decision | Standard output |
|---|---|
| refuse | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"four-loops: <reasons>"}}` |
| inform | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"four-loops: <text>"}}`, with no permission decision, so that Claude Code's own permission flow is unchanged |
| silence | nothing |

A failure of the hook itself, such as input that does not parse or an unknown argument, exits
with status 1, its reason on standard error and nothing on standard output. Claude Code reads
that status as a non-blocking error and lets the call go ahead, unless the hook is registered
with `onFailure: "block"` ([Install the hook](../how-to/install-the-hook.md)). The hook never
exits with status 2, which Claude Code reads as a refusal.

## Rules

An *item* is a function, struct, enum, union, trait, type alias, constant, static, module or
macro that an edit adds, counted by kind, scope and name: a declaration moved within a file is
not new. Items in test code (`#[cfg(test)]`, `#[test]` and the like) and the members of trait
implementations, whose names the trait fixes, are never judged.

| Rule | Applies to | Decision |
|---|---|---|
| store | an edit of any file under `.concepts/` | refuse, naming the route that keeps the rest of the file byte for byte: copy it out of `.concepts/`, edit the copy, then run `four-loops write <path> < copy`, with `--decision <id>` for the specification |
| retired | an item whose name holds a name that a ruling retired, as consecutive words | refuse, naming the replacement and the ruling |
| homeless | a struct, enum, union, trait or type alias that no concept's home names (when `[rust] homes`) | refuse: `four-loops home add <Concept> <Type>` if it serves an existing concept; otherwise the specification changes first, which a frozen store defers, and meanwhile the need is recorded as a `definition-defect` |
| rejected | an item whose name holds a word that a concept's entry lists under `avoid` without a sense, in a file that the concept's `paths` claim | refuse |
| advised | the same word elsewhere, or a word listed with a sense | inform |
| steer | an item added to a file that a concept's `paths` claim | inform: the concept's summary line and its operations |
| retired in text | a retired name brought into a file under `[words] paths`, counted by the lines that hold it, so that a line moved or changed is not new | refuse, naming the lines that bring the name in: a line kept word for word, wherever it moved, stands first for one that held it already |
| shell | a command that redirects to, or runs `tee`, `rm`, `touch`, `truncate` on a path under `.concepts/`; `cp`, `mv`, `install`, `ln` into it; `sed -i` on it; `git checkout` or `git restore` of it, or run in it through `-C` or `--work-tree`; or `four-loops open`, `ack` or `sweep --write-baseline` | refuse |
| broken store | a store that does not read | refuse edits of `.concepts/`; inform on edits of adapted Rust files; silence otherwise |

Heredoc bodies are left out of the shell rule, so that `four-loops write <path> <<'EOF'` with
Alloy's `->` and `=>` in its body passes. A body ends at the line that is its delimiter; a `<<`
that no such line follows, such as the shift of `$((1<<2))`, leaves out nothing. The shell rule
is evidence, not prevention: it reads neither the commands in backticks nor the argument of
`bash -c`, and an agent with a shell can always write a file, which the store's check then
reports as tampering.

## Words

A name splits into lower-case words at underscores and other separators, at a lower case
letter followed by a capital, before the last capital of an acronym, and between letters and
digits: `RelationName`, `relation_name` and `RELATION_NAME` give `relation`, `name`;
`HTTPServer` gives `http`, `server`; `sql2dbt` gives `sql`, `2`, `dbt`. A rejected word or a
retired name matches consecutive words of a name, its last word also in the plural (`s`,
`es`, `y` to `ies`). `placeholder` does not match `holder`.
