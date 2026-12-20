# The hook

`four-loops hook claude` implements Claude Code's command hook for three events:
`SessionStart` and `SubagentStart`, to which it answers with the page of concepts, and
`PreToolUse`, for which it decides from the edit, the file as it is and the store's vocabulary.
It reads one JSON object on standard input, answers on standard output, and never starts a JVM.
Inputs for other events are answered with silence.

## The start of a session

| Field read | Meaning |
|---|---|
| `hook_event_name` | `SessionStart`, which Claude Code sends at a start, a resumption, a clearing and, above all, after a compaction, when the agent has lost what it read; or `SubagentStart`, since a subagent does not receive what its session did |
| `cwd` | the folder whose stores are read; the process's own when absent |

The answer is the page that `four-loops concepts` prints for that folder
([commands](commands.md#the-page)), as `additionalContext`, under the event's own name. Claude
Code replaces a context of more than 10,000 characters by its first 2,000 and the path of a file.
So a page longer than 9,900 gives up detail, no more than it must, in this order: what each
operation does, the operations, then what each concept means and its entry's file. It never gives up
a concept's word or its words to avoid, and it says that `four-loops concepts` prints the whole. A
store that does not read is said, with the command that names what is wrong, and so is an entry that
does not. A folder in no project with a store gets silence.

## Before a tool call: the input

The fields it reads, as Claude Code writes them:

| `tool_name` | `tool_input` fields read |
|---|---|
| `Edit` | `file_path`, `old_string`, `new_string`, `replace_all` |
| `MultiEdit` | `file_path`, `edits` (each with the three fields above) |
| `Write` | `file_path`, `content` |
| `Bash` | `command` |

The store is the project's root store, the topmost `.concepts/` at or above the edited file, or
above `cwd` for a shell command, below the repository's root. The hook reads the edited file's
stores alone: the root store and each domain's store on the file's path that the root's lock
records, never by a walk of the tree. Their avoided words, homes, operations and paths apply;
a sibling domain's do not, and the names that the root's rulings retire apply everywhere
([the concept store](store.md#domain-stores)). A file in no project with a store, and any other tool,
get silence.

## Output

Every decision exits with status 0, and:

| Decision | Standard output |
|---|---|
| refuse | `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"four-loops: <reasons>"}}` |
| inform | `{"hookSpecificOutput":{"hookEventName":"<the event>","additionalContext":"four-loops: <text>"}}`, with no permission decision, so that Claude Code's own permission flow is unchanged |
| silence | nothing |

A failure of the hook itself, such as input that does not parse or an unknown argument, exits
with status 1, its reason on standard error and nothing on standard output. Claude Code reads
that status as a non-blocking error and lets the call go ahead, unless the hook is registered
with `onFailure: "block"` ([Install the hook](../how-to/install-the-hook.md)). The hook never
exits with status 2, which Claude Code reads as a refusal.

## Rules

An *item* is a function, struct, enum, union, trait, type alias, constant, static, module or
macro that an edit adds, counted by kind, scope and name: a declaration moved within a file is
not new. A *name inside an item* is a named field, an enum's variant, a parameter or a `let`
binding whose pattern is one identifier, counted the same way; closure parameters without a
type, destructuring patterns, and `match` and `for` bindings are not read. Test code
(`#[cfg(test)]`, `#[test]` and the like) and the members of trait implementations, whose names
the trait fixes, are never judged.

The rules `retired`, `homeless` and `rejected` advise by default: the decision is *inform*, with the
message of the refusal. Each refuses once `[rules] refuse` in `four-loops.toml` lists it
([the concept store](store.md#four-loopstoml)). The store's own guard always refuses.

| Rule | Applies to | Decision |
|---|---|---|
| store | an edit of any file under a `.concepts/`, a domain's too | refuse, naming the route that keeps the rest of the file byte for byte: copy it out of `.concepts/`, edit the copy, then run `four-loops write <path> < copy`, with `--decision <id>` for the specification; a domain's file is named from the project's root. While the store is frozen, the refusal for the specification, an entry, a record or the settings says instead what a frozen store records meanwhile |
| retired | an item whose name holds a name that a ruling retired, as consecutive words | inform, or refuse when raised, naming the replacement and the ruling; inside an item, inform |
| homeless | a struct, enum, union, trait or type alias that no concept's home names (when `[rust] homes`) | inform, or refuse when raised: `four-loops home add <Concept> <Type>` if it serves an existing concept; otherwise `four-loops decision new`, which proposes the new concept to the owner, in either state of the store |
| rejected | an item whose name holds a word that a concept's entry lists under `avoid` without a sense, in a file that the concept's `paths` claim, unless an item of that kind, scope and name stands already in another adapted file, which the edit then moves or copies | inform, or refuse when raised |
| advised | the same word elsewhere, or moved, or inside an item, or a word listed with a sense; never in a parameter or a local unless the word's `roles` name them, nor in the files of a concept that the word's `allow` names | inform |
| guidance | an added name that a verdict names, or an added item | inform, after the verdicts: see [Guidance](#guidance) |
| steer | an item added to a file that a concept's `paths` claim | inform: the concept's summary line and its operations |
| retired in text | the rule `retired`, for a retired name brought into a file under `[words] paths`, counted by the lines that hold it, so that a line moved or changed is not new | inform, or refuse when raised, naming the lines that bring the name in: a line left unchanged, wherever it moved, stands first for one that held it already |
| shell | a command that redirects to, or runs `tee`, `rm`, `touch`, `truncate` on a path under `.concepts/`; `cp`, `mv`, `install`, `ln` into it; `sed -i` on it; `git checkout` or `git restore` of it, or run in it through `-C` or `--work-tree`; or `four-loops decision accept`, `open`, `ack` or `sweep --write-baseline`, which are the owner's | refuse |
| broken store | a store that does not read | refuse edits of `.concepts/`; inform on edits of adapted Rust files; silence otherwise |

Heredoc bodies are left out of the shell rule, so that `four-loops write <path> <<'EOF'` with
Alloy's `->` and `=>` in its body passes. A body ends at the line that is its delimiter; a `<<`
that no such line follows, such as the shift of `$((1<<2))`, leaves out nothing. The shell rule
is evidence, not prevention: it reads neither the commands in backticks nor the argument of
`bash -c`, nor what a harness's other tools run, such as one that types into a terminal; and an
agent with a shell can always write a file, which the store's check then reports as tampering.

## Guidance

When an edit adds a name that a verdict names, or an item, the hook reads the declarations of
every adapted file, items and names inside them outside tests, the edited file as the edit
leaves it, so that its places are lines of the file after the edit, and adds what it knows:

- the name with each retired name replaced by its replacement and each rejected word by the
  first word of its `use`, in the name's case and number, and whether a declaration of the
  tree is named so already, with its place: a bare word's `use` is by default its concept's
  name; a word with a sense and no `use` suggests nothing;
- for an added item, the declarations of its role (a type, a function and so on) whose names,
  each read in the words of its own file's concepts, read as the item's does: two names that
  the store's words make one, such as `retired_cars` and `decommissioned_vehicles` where
  `car` and `retired` are avoided, whichever is added second;
- once per edit, each concept that rejects a word of the added names: its entry, its summary
  and where the first four types of its home stand;
- for an added type that a type of another file names: its place, and that the sweep would
  report the two as defined twice, when the files' nearest stores lie on one path, or when a
  home of a store above both names the type: a sibling domain's type of one name is no twin,
  as its names are no synonyms and bear no suggestion; and when the name is a concept's own,
  added in a file that concept's `paths` claim, while the other stands outside them, the
  rename of the other, after its file's concept or its file, that would leave the word to its
  concept.

The sweep gives none of this.

The hook keeps the declarations that it parsed in the store's cache, `bearers.json`, by the
digest of each file's text and the build that read them (four-loops' version, and the
sources of its adapter and grammar), so that the next call parses only a file whose text changed;
the edited file is read from the edit, and its text after the edit is kept, so that the next
call finds it once the edit is made. The cache is written whole when the tree's texts differ
from those it holds, so that it keeps the last tree read; a cache that does not read, that
another build wrote, or that cannot be written, costs a parse and never fails the call. A
cache shared by several trees through `FOUR_LOOPS_CACHE` stays right, but keeps only the last
tree's texts, so it saves nothing across trees that differ. On a tree of 5,300 lines, a guided
answer takes about 10 ms with the cache and 33 ms without it, against 5 ms without guidance;
on a tree of 47,000 lines, about 30 ms with it and 230 ms without it.

## Words

A name splits into lower-case words at underscores and other separators, at a lower case
letter followed by a capital, before the last capital of an acronym, and between letters and
digits: `RelationName`, `relation_name` and `RELATION_NAME` give `relation`, `name`;
`HTTPServer` gives `http`, `server`; `sql2dbt` gives `sql`, `2`, `dbt`. A rejected word or a
retired name matches consecutive words of a name, its last word also in the plural (`s`,
`es`, `y` to `ies`). `placeholder` does not match `holder`.
