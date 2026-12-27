# Acceptance

The meaning of a concept is its owner's. Anyone may propose a change of [its entry](entry.md) or of
[its claims](claims.md); only the owner accepts, at a terminal. What they accepted is recorded, and
any change since then shows as awaiting them, without failing the check.

## The files

| File | Holds | Written by |
|---|---|---|
| `CONCEPT.md`, `CONCEPT.als` | the entry and its claims, as they stand | the owner, or `four-loops accept` from a proposal |
| `CONCEPT.proposed.md`, `CONCEPT.proposed.als` | a proposal: the whole new text of the file beside it | anyone |
| `.four-loops/accepted/<name>.toml` | what the owner accepted of one concept | `four-loops accept` |

A folder that holds a `CONCEPT.proposed.md` and no `CONCEPT.md` proposes a concept for the first time.

One proposal waits for a file at a time. Whoever proposes next goes on from it: a text written from the entry
alone would take its place, and the owner would never see what it asked.

A record is named after the concept: its title in lowercase, each run of characters other than
letters and digits made one hyphen. *Photo album* gives `photo-album.toml`. Two concepts whose
titles give the same file are of one name, which is an error. There is one record per concept, so
that two branches conflict only where both accepted the same one.

```toml
# What the owner accepted, written by `four-loops accept` at a terminal. An edit here accepts nothing.
concept = "Run"
on = 2026-12-22
words = "An interrupted run may start again."

[files]
"CONCEPT.als" = "sha256:..."
"CONCEPT.md" = "sha256:..."
```

The records count even where git ignores them, and so do the [questions](questions.md#the-file). A file whose
name begins with `.`, such as the lock that an editor leaves there, is neither. A file under a name that four-loops
does not give, such as the copy that a synchronizer of folders leaves where two machines wrote one record, does not read.

`words` is there when the owner gave some. A digest is that of the file's content, in which the ends of
lines `\r\n` count as `\n`. The folder is not recorded, so that moving it asks nothing of the owner.

## The name of a concept

It is the title of its `CONCEPT.md`. The title of a proposal counts only where there is no entry. When a
proposal changes the title, one `yes` writes the record of the new name and removes the former one.

## How a concept stands

`four-loops check` gives one line for each concept that awaits the owner, and passes all the same:

| Line | When |
|---|---|
| `awaiting the owner: acceptance: Run was never accepted` | no record bears its name |
| `awaiting the owner: acceptance: Run is to be accepted again: its record does not read` | an error names that record too, and says why |
| `awaiting the owner: acceptance: Run changed since 2026-12-22: src/run/CONCEPT.md` | a file differs from its digest, appeared or went |
| `awaiting the owner: acceptance: Run has a proposal: src/run/CONCEPT.proposed.md` | a proposal waits, whatever the state of the files |
| `awaiting the owner: acceptance: Run is gone, accepted on 2026-12-22` | a record is there, and no entry or proposal bears its name |

Where a proposal waits, the check reads the entry and the claims as proposed: the text of the
proposal, and the file as it stands where nothing is proposed for it. An entry that does not read
is an error, and awaits nobody until it is mended.

A record that does not read, such as one that holds the marks of a merge, is an error that names the
command that mends it. It accepts nothing: `accept` shows the whole text again and writes it anew. Where no
concept bears the name of the file, as with a copy, that command removes it, once the owner says `yes`. This ends no
acceptance, since such a file accepts nothing.

## accept

`four-loops accept [<concept>]`, for the owner, at a terminal. It goes through all that awaits them,
one concept after another, those that are gone first, or through one concept, named by its title or by its
folder, whose last part will do, in any case: `Run`, `run`, `src/run`. A folder comes before a title, and a title
before the last part of a folder. A name that several concepts bear is refused, with the folder of each.

For each, it shows in this order:

1. The concept, its folder and how many there are.
2. Whether the claims hold, as they would be accepted: `With the proposal, its claims hold: no case was found against them.
   They quote 2 of its sentences.`, or `As it stands, ...` where nothing is proposed. The number is that of the sentences
   of the text that a `check` quotes, whole or in part, each once: the others were not tried. Where some claims break, it
   names them, with what the check finds: `its sentences may not all hold together (EndsOnce)`. Claims that break, or that
   no Alloy could check, do not prevent the owner from accepting.
3. Why the concept awaits them. While a [question](questions.md) about it is open, a line names the first one, which
   is to be answered first: `A question about it is open, one-shelf: answer it first, since your answer may change this
   text.` The owner may accept all the same.
4. What they accept. For a proposal over files that stand as they were last accepted, it is the lines that
   change: `-` before a line that goes, `+` before one that comes, each group under the heading of its
   section or, in the claims, under the last line above it that is not indented. A line that stays may
   come to mean something else when one above it changes. So the whole text of the file follows the lines
   when one of them is the heading of a section or a mark of a fenced block or, in the claims, holds a
   brace or a mark of a comment, `/*` or `*/`. In every other case it is the whole text of each file.
   Above the text of the entry, the claims stand under a heading that says that they are for the solver, and that the
   owner need not read them. Where a proposal changes the claims alone, the heading does not say so.
   For a concept that is gone, it is only that. For a [record that does not read](#how-a-concept-stands) and whose name no
   concept bears, it is the reason, then `No concept bears its name, and it accepts nothing.`
5. Once more, right above the line that they type, since the text may fill several screens: whatever the
   second line says but that its claims hold, then `The lines above the text say more.`, and the line on the question that
   is open.

Then it takes one line, whose first word, in any case, decides. A space or one of `,` `.` `:` `;` `!`
ends that word:

| Line | Does |
|---|---|
| `yes`, with words after it or not | Accepts what was shown. Each proposal takes the place of its file, and the digests are recorded with the day and the words. For a concept that is gone, it ends its acceptance: `Ended: the acceptance of Run.` For a record that does not read and whose name no concept bears, it removes that file alone: `Removed: .four-loops/accepted/run-1.toml.` |
| `no`, with a reason or not | Removes the proposal, and prints the reason back; no file of the project keeps it, but [the journal](journal.md) does. Where no proposal waits, it changes no file, and the text still awaits the owner. |
| anything else, an empty line included | Changes nothing, and goes on to the next concept. `not yet`, `no-one asked` and `yes?` are neither `yes` nor `no`. |
| the end of the input, Ctrl-D | Changes nothing, and ends the round. What was accepted before it is kept, and the line for git is given. While another concept waits after this one, the prompt says so. |

A line answers the text shown above it: what was typed or pasted before the prompt appears is thrown away.

What the owner was shown is what is accepted: when a file of the concept changed while they read, nothing is
accepted or declined, and they are told so.

A character that a terminal would obey, that shows nothing or that reorders a line is shown as
`\u{1b}`, here and in all that `check` and the refusals print: every control character but the newline and
the tab; those that show nothing, which Unicode lists as `Default_Ignorable_Code_Point`, such as
the soft hyphen, the variation selectors and the tags; the marks of direction, U+202A to U+202E and U+2066 to
U+2069; the separators U+2028 and U+2029; the marks of annotations, U+FFF9 to U+FFFB.

A line that is shown is a line of the text, which ends at `\n` alone. A carriage return right before it is
Windows' and changes nothing: a proposal that differs only by these shows `(no line changes)`. Anywhere else it
stays inside its line, as `\u{d}`. Alloy ends a line there too, and would obey what the owner takes for the rest of a
comment: claims that hold such a carriage return [are refused](claims.md#the-file).

A concept is not put to the owner, and the reason is printed, when its entry does not read, when Alloy
[refuses its claims](claims.md#how-a-finding-is-written), such as those that do not parse, when they hold a
carriage return alone, or when a proposal gives it the name of another concept, or of one that is gone until the
owner ends its acceptance. Of two proposals of one name, the first that the owner accepts takes it, and the other
is then refused. `four-loops decline` still removes such a proposal.

When the entry that is accepted holds the sentence that the owner chose in [an answer](questions.md), that
answer is marked as followed.

After each acceptance, what is made from the entries is written again, as [`four-loops
page`](commands.md#page) does. When that cannot be, such as while another entry does not read, it says so, and
the acceptance stands.

It ends with the line that keeps in git what was accepted and what was written with it, whatever is staged. Until that
is committed, no other worktree has it. For several concepts, the title of the commit counts them and its body names
them. A record removed since it did not read is no concept: the commit says `Remove a record that does not read`, in its
title when that is all, else in its body.

What is written again speaks of every concept of the project, and `check` would fail wherever the page came without the
entries that it names. So the line then adds the entry and the claims of each other concept that the last commit does
not hold yet, or the proposals of one that is only proposed. This accepts nothing: such a concept awaits the owner as
before, now in every worktree. The body of the commit names it, as in `Add what the page names too: Queue`. The line
holds nothing else: neither a proposal that changes an entry, nor an entry that was committed and edited since.

It leaves out what git ignores and does not track, which git would refuse. A sentence above it then names these files, since no other
worktree and no clone will have them: `Git ignores .four-loops/accepted/invoice.toml, CLAUDE.local.md: no other worktree and no
clone will have it.` Where git ignores all that was written, there is that sentence and no line.

The line is given too when an error ends the round. While a merge, a rebase or a cherry-pick is under way, the line
adds all this to it and commits nothing: the commit that ends it keeps it. Where git has none to make, as in a rebase
stopped at `break`, the owner commits what was added, and a sentence above the line says so.

```console
$ four-loops accept

Run, in src/run/ (1 of 1)

It has no claims.
It stands as you last accepted it.
A proposal waits, CONCEPT.proposed.md: these are the lines that it changes.

---- CONCEPT.md
  ## Words to use
- - status
  ## Words to avoid
+ - status: say outcome

`yes` accepts it, `no` declines the proposal, each with words after it if you like. Anything else changes nothing.
> yes, a status is how a run goes on
Accepted: Run.

This line keeps it in git, without which no other worktree has it:

git -C '/home/me/photos' add -- '.four-loops/accepted/run.toml' 'AGENTS.md' 'src/run/CONCEPT.md' && git -C '/home/me/photos' commit -m 'Accept Run' -- '.four-loops/accepted/run.toml' 'AGENTS.md' 'src/run/CONCEPT.md' 'src/run/CONCEPT.proposed.md'
```

When nothing awaits the owner here, it says so, and names each other worktree of the repository in which
something does, with the command to run there. Where they named a concept, it says so of that one alone, `Nothing of
Shelf awaits you here.`, for another may await them.

## decline

`four-loops decline <concept>`, for the owner, at a terminal, removes the proposal of a concept at once, and
prints the line that keeps this in git when git tracked the proposal. When the concept was only proposed, [the
page](page.md#the-line-of-a-concept-that-is-only-proposed) loses its line, as after a `no`: what is made from the
entries is then written again, as after an acceptance. Where no proposal waits, it changes nothing and says how the
concept stands.

## Exit statuses

| Status | When |
|---|---|
| 0 | Whatever the owner types, and when nothing awaits them. |
| 1 | Standard input is no terminal: nothing is shown and nothing changes. Or a concept could not be put to the owner, or changed while they read. |
| 2 | The project has no concept of that name or in that folder, or several, or there is no project. |
