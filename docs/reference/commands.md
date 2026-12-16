# Commands

`four-loops <command> [options]`. Every command but `init` and `hook` finds the store at or
above the current folder, or at `--root <folder>`. Paths of the store may be given as the
shell sees them (`.concepts/book.en-GB.md`) or relative to the store (`book.en-GB.md`). Every
command but `migrate` refuses a store written before pairs, with `spec/` and `en/`, status 2,
saying how to move it.

| Status | Meaning |
|---|---|
| 0 | The store passes, or the change is recorded. |
| 1 | The check finds a problem, or the change is refused; the reason is printed. |
| 2 | The command cannot run: no store, no lock (for `check`), a store before pairs (but for `migrate`), no Alloy jar, a `FOUR_LOOPS_ALLOY_NATIVE` that names no folder, a revision git does not know or a file of the store it cannot read there (for `diff`), an unset `FOUR_LOOPS_WORDNET` or a file that is not WN-LMF (for `wordnet`). A specification that does not parse, or a JVM that does not start, is a finding of `check`, status 1. |
| 3 | `check` only: undecided, a command of Alloy passed its deadline. |

## Concepts

| Command | What it does |
|---|---|
| `init --locale <tag>` | Creates `.concepts/` at the root, with its settings, README, folders and lock, open. The locale of the entries, a BCP 47 tag such as `en-GB` or `en-US`, goes into the settings ([store.md](store.md)). |
| `migrate --locale <tag>` | Moves a store written before pairs, a root module under `spec/` and entries under `en/`, to pairs, in either state, which it keeps ([migrate to pairs](../how-to/migrate-to-pairs.md)). It cuts the module into paragraphs and writes each beside the entry that names it, or near what it references; rewrites the short annotations; moves each entry to `<stem>.<tag>.md`, restamping those that were in step; removes `root` from the settings and adds `locale`; replaces the README that `init` wrote. Before writing anything, it has Alloy describe the new files and stops, changing nothing, unless every paragraph and annotation reads as it did. It refuses a store whose files differ from its lock, and one of several modules. It prints each file written, then the advice on entries that cite their facts. It commits nothing. |
| `check [--fresh]` | Checks the store: integrity against the lock, records, translations, then the specification with Alloy ([checks.md](checks.md)). Prints one line per finding, `error:` or `warning:`, then a line `alloy:` and `passed:` or `failed:`. Results are cached; `--fresh` runs Alloy again. |
| `adopt [<path>...] [--decision <id>]` | Validates the edits made by hand to the named files, or to every changed file, and records them in the lock. A change to the specification needs `--decision`, an accepted ruling, and passing checks. On a store without a lock, written by hand, it records every file, open; when HEAD holds a lock, it is refused instead, and `git restore` brings the lock back. An entry is stamped with the digest of the fragment it translates, and advised of the facts and assertions of its pair that it never names, so each change to the specification is recorded first or adopted in the same call; naming an unchanged entry approves it again, an edit that a frozen store refuses. |
| `write <path> [--decision <id>]` | Writes a file of the store from standard input, then adopts it; when the adoption is refused, the file returns to what it was. This is how agents change the store. |
| `restore <path>...` | Returns files to their recorded version, the one in HEAD whose digest the lock records; a file the lock does not record is removed. A path that is no managed file ([store.md](store.md)), such as the lock, the cache or a file that has no place in the layout, is refused, and nothing changes; so is a path that is neither recorded nor present, or whose recorded version HEAD lacks. |
| `freeze` | Freezes the store while plans are executed: the specification and translations stop changing ([store.md](store.md)). It runs the check first, from the cache when it can, and refuses a store that does not pass it, changes not adopted and undecided commands included, listing the errors: a frozen store could not mend them. With a specification, it needs the Alloy jar, as `check` does. |
| `open` | Opens the store for work on concepts. The hook refuses it to agents. |
| `wordnet <word>` | Looks a word or a phrase up in the wordnet that `FOUR_LOOPS_WORDNET` names, to inspire the author of a concept ([find words to avoid](../how-to/find-words-to-avoid.md)). The word is looked up as written, else as its words, as a name splits into them (`BaseRelation` and `base_relation` as `base relation`), else by its last word. It prints a heading, `<word> in <label> <version>: <n> senses`, with `, looked up as <last word>,` after the word when it falls back to its last word; then each sense, in the wordnet's order, as `(<part of speech>) <definition>`, followed by its synonyms, one a line, `  <synonym>: <n> names, <mark>`, the most used first, then alphabetically, or `  no synonym`; then a line saying that the hook judges only the words that entries list under `avoid`. A synonym's number counts the names that an `avoid` would judge, items, fields and variants outside tests but members that a trait names, which hold its words consecutively, the last possibly plural; `1 name` in the singular; its mark is `avoided by <concept>` (a word that the concept's entry lists under `avoid`, with a sense or not), `concept <concept>` (a concept's name) or `new`. It writes nothing but the store's cache of parses. The hook, the sweep and `check` never read the wordnet. |

## Records

| Command | What it does |
|---|---|
| `decision new --id <id> --title <text> [--kind ruling\|open-question] [--text <text>] [--retire <old>[=<new>]]...` | Records a ruling, accepted, or an open question, open; while frozen, only an open question, pending. `--retire` makes a name refused for good, with its replacement. |
| `decision settle <id> [--by <id>]` | Settles an open question, or supersedes a ruling, which needs `--by`. |
| `difference new --id <id> --concept <name>... --class <class> --summary <text> [--disposition <d>] [--until <date>] [--ruling <id>] [--evidence <text>]...` | Records a difference between code and specification; while frozen, pending. Classes: `code-defect`, `definition-defect`, `aspiration`, `intended-gap`, each in one of the two roles of a difference ([store.md](store.md)), which `--help` gives; dispositions: `acknowledged`, `to-remove`, `accepted`, `permanent`. |
| `difference close <id> --by <change>` | Closes a difference, naming the change that closed it. |
| `ack <id>` | Acknowledges a pending decision or difference. The hook refuses it to agents: acknowledgement is the owner's. While the store is frozen, commit the record first: the policy judges the acknowledgement against the record as it is in HEAD. |
| `home add <concept> <type>` | Adds a type to a concept's home in `code.toml`, for a concept that the store defines. |

## Code

| Command | What it does |
|---|---|
| `hook claude` | Reads one Claude Code hook input on standard input and answers ([hook.md](hook.md)). Never starts a JVM. |
| `sweep [--prune \| --write-baseline]` | Checks every file that the Rust adapter or the word checks read against the vocabulary, and `code.toml` against the code. Violations in `baseline.toml` are accepted; entries that no longer occur are reported as stale. `--prune` removes them, in either state, from the baseline as recorded, committed or not, and refuses a baseline changed outside four-loops; `--write-baseline` accepts every current violation, on an open store only. |
| `diff <revision>` | Prints the store's change by meaning since a git revision: declarations of the specification added, removed and changed, and records, entries, homes and state changed. A revision whose store is before pairs is refused: `migrate` verified that move itself. |
