# Commands

`four-loops <command> [options]`. Every command but `init` and `hook` finds the project's
root store, the topmost `.concepts/` at or above the current folder, below the repository's
root, or at `--root <folder>`, which names the project's root and refuses a folder that lies
below another store, which makes it a domain's. Paths of the store may be given as the shell
sees them (`.concepts/book.en-GB.md`) or relative to the root store (`book.en-GB.md`); a
domain's file by its path from the project's root (`src/lending/.concepts/fine.als`), from
the current folder (`.concepts/fine.als` in `src/lending`), or absolute
([the concept store](store.md#paths)). Every command but `migrate` refuses a store written before
pairs, with `spec/` and `en/`, status 2, saying how to move it.

| Status | Meaning |
|---|---|
| 0 | The store passes, or the change is recorded. |
| 1 | The check finds a problem, or the change is refused; the reason is printed. `freeze`, `adopt` and `write` also answer so when they need the Alloy jar and find none. |
| 2 | The command cannot run: no store, no lock (for `check`, `concepts` and `sweep`), a store before pairs (but for `migrate`), a store that exists already or a locale that is none (for `init`), a path outside the project, a `--root` that is a domain's, no Alloy jar (for `check` and `diff`), a `FOUR_LOOPS_ALLOY_NATIVE` that names no folder, a revision git does not know or a file of the store it cannot read there (for `diff`), an unset `FOUR_LOOPS_WORDNET` or a file that is not WN-LMF (for `wordnet`). A specification that does not parse, or a JVM that does not start, is a finding of `check`, status 1. |
| 3 | `check` only: undecided, a command of Alloy passed its deadline. It comes before 1: the check may have found errors as well, which it prints. |
| 4 | `check` only: awaiting the owner. Nothing fails, and the owner has not accepted the specification as it is. |

## Concepts

| Command | What it does |
|---|---|
| `init --locale <tag>` | Creates `.concepts/` at the root, with its settings, README, folders and lock, open. The locale of the entries, a BCP 47 tag such as `en-GB` or `en-US`, goes into the settings ([the concept store](store.md)). It refuses a folder that a store lies above or below, naming it: a project has one root store, and the stores below it are domains, which begin with their first file ([add a domain](../how-to/add-a-domain.md)). |
| `migrate --locale <tag>` | Moves a store written before pairs, a root module under `spec/` and entries under `en/`, to pairs, in either state, which it keeps ([migrate to pairs](../how-to/migrate-to-pairs.md)). It cuts the module into paragraphs and writes each beside the entry that names it, or near what it references; rewrites the short annotations; moves each entry to `<stem>.<tag>.md`, restamping those that were in step; removes `root` from the settings and adds `locale`; replaces the README that `init` wrote. Before writing anything, it has Alloy describe the new files and stops, changing nothing, unless every paragraph and annotation reads as it did. It refuses a store whose files differ from its lock, and one of several modules. It prints each file written, then the advice on entries that cite their facts. It commits nothing. |
| `check [--fresh]` | Checks the store and every domain's store, which a walk of the tree finds: integrity against the lock, records, translations, then each store's specification with Alloy, in its own assembly ([checks](checks.md)). Prints one line per finding, `error:`, `awaiting the owner:` or `warning:`, then three lines per assembly, `alloy:`, `runs:` and `pairs:`, the first named after its store when there are several, and `passed:`, `awaiting the owner:`, `undecided:` or `failed:`. Results are cached; `--fresh` runs Alloy again. |
| `adopt [<path>...] [--decision <id>]` | Validates the edits made by hand to the named files, or to every changed file, and records them in the lock. A change to the specification needs `--decision`, the ruling that it follows, proposed or accepted, and passing checks; the owner then accepts it, with `decision accept`. On a store without a lock, written by hand, it records every file, open; when HEAD holds a lock, it is refused instead, and `git restore` brings the lock back. An entry is stamped with the digest of the fragment it translates, and advised of the facts and assertions of its pair that it never names, so each change to the specification is recorded first or adopted in the same call; naming an unchanged entry approves it again, and naming an unchanged file of the specification with `--decision` cites that ruling, each an edit that a frozen store refuses. |
| `write <path> [--decision <id>]` | Writes a file of the store from standard input, then adopts it; when the adoption is refused, the file returns to what it was. An empty input, as a mistake of a shell gives, is refused and writes nothing. This is how agents change the store. |
| `restore <path>...` | Returns files to their recorded version, the one in HEAD whose digest the lock records; a file the lock does not record is removed. A path that is no managed file ([the concept store](store.md)), such as the lock, the cache or a file that has no place in the layout, is refused, and nothing changes; so is a path that is neither recorded nor present, or whose recorded version HEAD lacks. |
| `restore --accepted` | Puts the specification and its entries back as the last commit that holds a specification that the owner accepted has them, and adopts them under the ruling by which they accepted it: what follows when the owner declines a draft. Files that the draft added go, and so does any other change of an entry since; a file already put back by hand is recorded as the owner accepted it. Nothing goes over what the owner accepted: a specification recorded as accepted stays as it is, and one that they accepted since that commit, and that no commit holds, is named and the command refused. When it is refused, as on a frozen store, every file returns to what it was. It needs what `check` needs. |
| `freeze` | Freezes the store while plans are executed: the specification and translations stop changing ([the concept store](store.md)). It runs the check first, from the cache when it can, and refuses a store that does not pass it, changes not adopted, undecided commands and a specification that awaits the owner included, listing them: a frozen store could not mend them. With a specification, it needs the Alloy jar, as `check` does. |
| `open` | Opens the store for work on concepts. The hook refuses it to agents. |
| `concepts [<path>]` | Prints the *page* of concepts of a file or a folder, by default the current folder, in Markdown ([the page](#the-page)). It reads the stores that the lock records, as the hook does, and no code; it writes nothing. The hook gives the same page to an agent at the start of a session ([the hook](hook.md#the-start-of-a-session)). |
| `wordnet <word>` | Looks a word or a phrase up in the wordnet that `FOUR_LOOPS_WORDNET` names, to inspire the author of a concept ([find words to avoid](../how-to/find-words-to-avoid.md)), against the stores of the current folder: from the project's root, the root store's, and from a domain's folder, the domain's too. The word is looked up as written, else as its words, as a name splits into them (`BaseRelation` and `base_relation` as `base relation`), else by its last word. It prints a heading, `<word> in <label> <version>: <n> senses`, with `, looked up as <last word>,` after the word when it falls back to its last word; then each sense, in the wordnet's order, as `(<part of speech>) <definition>`, followed by its synonyms, one a line, `  <synonym>: <n> names, <mark>`, the most used first, then alphabetically, or `  no synonym`; then a line saying that the hook judges only the words that entries list under `avoid`. A synonym's number counts the names that an `avoid` would judge, in the files that the current folder's stores meet, a sibling domain's left out: items, fields and variants outside tests but members that a trait names, which hold its words consecutively, the last possibly plural; `1 name` in the singular; its mark is `avoided by <concept>` (a word that the entry of a concept of those stores lists under `avoid`, with a sense or not), `concept <concept>` (a concept's name) or `new`. It writes nothing but the store's cache of parses. The hook, the sweep and `check` never read the wordnet. |

### The page

The page is what an agent needs of a project's words before it names anything. It says how to use
the words, then gives:

- that the store is frozen, when it is, and how a need that the code finds is recorded then;
- the rulings that are proposed and that the owner has not accepted yet, when there are any;
- the names that the rulings of the project retired, each with what to say instead, when there are any;
- for each store of the path, the root's first, a heading, `## src/lending/.concepts/`, and one
  line per entry: the concept, its summary, its words to avoid, each followed in brackets by its
  sense and by what to say instead when that is not the concept's name, and its entry's file. Below
  it, one line per operation of its home, as `code.toml` gives it;
- for a folder that holds domains of its own, the command that prints each domain's page. A sibling
  domain's words are left out.

```markdown
- **Loan**: One book lent to one member. Avoid: borrowing, checkout (say lend). [loan.en-US.md]
  - Loan::open: lends a book to a member.
```

## Records

| Command | What it does |
|---|---|
| `decision new --id <id> --title <text> [--kind ruling\|open-question] [--text <text>] [--supersedes <id>]... [--retire <old>[=<new>]]...` | Records a ruling, `proposed`, or an open question, `open`; while frozen, a question is pending. `--supersedes` names a ruling that gives way to this one, and `--retire` a name to refuse for good, with its replacement: both take effect when the owner accepts the ruling. |
| `decision accept <id>` | The owner's. Shows a proposed ruling, the rulings and the names that give way to it, and, when the specification follows it, what changed since the last commit that holds a specification that the owner was shown and accepted, as `diff` prints it, with the `git diff` that shows every line, comments included. When no commit holds one, it says that the owner's word is for the whole specification, names its files, and shows what changed since the last commit that holds another, if one does. A character that a terminal would obey, such as an escape, is printed by its code. Then asks for the owner's words on a line: they accept the ruling, and the specification that follows it, and the record keeps them ([the concept store](store.md#decisions)). An empty line changes nothing, status 1. In either state. It asks at a terminal, and refuses, status 1, when standard input is not one, when a file of the store was changed outside four-loops, and when the store changed while it waited. The ruling that the specification follows is accepted again when the specification has changed since, or when it was accepted before four-loops kept acceptances; any other accepted ruling is refused. The hook refuses it to agents. |
| `decision settle <id> [--by <id>]` | Settles an open question, or withdraws a proposed ruling, on an open store. `--by` names the accepted ruling that answers it. It refuses a ruling that the owner accepted, which gives way only to one that they accept. |
| `difference new --id <id> --concept <name>... --class <class> --summary <text> [--disposition <d>] [--until <date>] [--ruling <id>] [--evidence <text>]...` | Records a difference between code and specification; while frozen, pending. A concept is one of any store; a name that several stores define is given as `<folder>: <name>`, `--concept "src/lending: Fine"`. Classes: `code-defect`, `definition-defect`, `aspiration`, `intended-gap`, each in one of the two roles of a difference ([the concept store](store.md)), which `--help` gives; dispositions: `acknowledged`, `to-remove`, `accepted`, `permanent`. |
| `difference close <id> --by <change>` | Closes a difference, naming the change that closed it. |
| `ack <id>` | Acknowledges a pending decision or difference. The hook refuses it to agents: acknowledgement is the owner's. While the store is frozen, commit the record first: the policy judges the acknowledgement against the record as it is in HEAD. |
| `home add <concept> <type> [--domain <folder>]` | Adds a type to a concept's home in the `code.toml` of the store that defines the concept, among the stores that the lock records: a domain's holds `[concept.*]` alone, opened by the root's `header`. When several stores have a concept of that name, `--domain` names the folder of the one meant, from the project's root. |

## Code

| Command | What it does |
|---|---|
| `hook claude` | Reads one Claude Code hook input on standard input and answers ([the hook](hook.md)). Never starts a JVM. |
| `sweep [--prune \| --write-baseline]` | Checks every file that the Rust adapter or the word checks read against the vocabulary, and `code.toml` against the code. A violation of a rule that `[rules] refuse` lists ([the concept store](store.md#four-loopstoml)) prints `error:` and fails; of another rule, `advice:`, and the sweep passes. What `code.toml` names and the code lacks fails whatever `[rules] refuse` says. Violations in `baseline.toml` are accepted, and not printed; entries that no longer occur are reported as stale. `--prune` removes them, in either state, from the baseline as recorded, committed or not, and refuses a baseline changed outside four-loops; `--write-baseline` accepts every current violation, whether its rule refuses or not, but those of the rule `advised`, on an open store only. |
| `diff <revision>` | Prints the store's change by meaning since a git revision: declarations of the specification added, removed and changed, each whole, and a changed one as it was too, with what the files say between them, such as a command, an `open` or a macro, and records, entries, words to avoid, homes, rules that refuse and state changed. Each store's declarations, taken from its own assembly, entries, words to avoid and homes have sections of their own, `## Specification of src/lending`, when the project has several stores. A revision whose store is before pairs is refused: `migrate` verified that move itself. |
