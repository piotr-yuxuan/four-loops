# The claims of a concept

A claim states a sentence of an entry in Alloy, so that a solver can try to break it. The claims of
a concept are the file `CONCEPT.als` of its folder, beside its [entry](entry.md); a concept may have
none. [`four-loops check`](commands.md#check) checks them. A sentence that several concepts keep together
is claimed in one more file, `TIES.als`, of which [the claims across concepts](#claims-across-concepts) say more.

```mermaid
flowchart LR
  file["CONCEPT.als"] --> reads{"Alloy reads it,<br/>and it holds no<br/>word of time"}
  reads -->|yes| consistent{"some instance<br/>satisfies<br/>every fact"}
  consistent -->|yes| rest{"each other check<br/>finds what<br/>it looks for"}
  rest -->|yes| pass["passed"]
  rest -->|"no answer in time"| undecided["undecided"]
  consistent -->|"no answer in time"| undecided
  rest -->|no| error["error"]
  consistent -->|"no: the rest<br/>is not tried"| error
  reads -->|"no: nothing<br/>else is tried"| error
```

Two things that are not found are no error: a claim that breaks [awaits the owner](#a-claim-that-breaks) while a question about it is open, and a
predicate that Alloy [cannot search](#the-checks) gets a note.

| To know | Read |
|---|---|
| what a `CONCEPT.als` may hold | [The file](#the-file), [the sentence of a claim](#the-sentence-of-a-claim), [actions, over two moments](#actions-over-two-moments) |
| what is checked, and at which scope | [The checks](#the-checks) |
| what a line of `check` says | [How a finding is written](#how-a-finding-is-written), [a claim that breaks](#a-claim-that-breaks), [no verdict](#no-verdict) |
| how to claim what several concepts keep | [Claims across concepts](#claims-across-concepts) |
| what runs, and what is kept | [The solver](#the-solver), [the cache](#the-cache) |
| what a claim that holds is worth | [What a claim is worth](../why/what-a-claim-is-worth.md) |

These are the claims of the concept *Run*, whose entry stands whole in [the entry of a concept](entry.md):

```alloy
sig Work {}
abstract sig Outcome {}
one sig Done, Failed, Interrupted extends Outcome {}
sig Run { work: one Work }

-- What is known at one moment.
sig State { started: set Run, outcome: Run -> lone Outcome }

pred start[pre, post: State, r: Run] {
  r not in pre.started
  post.started = pre.started + r and post.outcome = pre.outcome
}
pred finish[pre, post: State, r: Run, o: Outcome] {
  r in pre.started and no pre.outcome[r]
  post.started = pre.started and post.outcome = pre.outcome ++ r -> o
}
-- Any action of the concept.
pred step[pre, post: State] {
  (some r: Run | start[pre, post, r]) or (some r: Run, o: Outcome | finish[pre, post, r, o])
}

-- "A run ends once."
assert EndsOnce {
  all pre, post: State, r: Run |
    step[pre, post] and some pre.outcome[r] implies post.outcome[r] = pre.outcome[r]
}
check EndsOnce for 4

-- "After a piece of work is started as a run, and the run ends, whoever asks later is told how it ended"
run Story {
  some disj a, b, c: State, r: Run | start[a, b, r] and finish[b, c, r, Failed]
} for 4
```

## The file

- The file is written for Alloy 6.2, one module per concept. It opens no other file of the project, as [`TIES.als`](#claims-across-concepts) alone does:
  Alloy reads it alone, so that only the modules of Alloy's own library, such as `util/ordering`,
  can be opened. Claims that open a file found elsewhere on the disk are refused.
- A line ends at `\n` or `\r\n`. A carriage return alone is an error, for which Alloy is not needed: it ends a line,
  and so a comment, for Alloy, but not for whoever reads the file. So are U+0085, U+2028 and U+2029, the other
  separators of lines, at which Alloy counts one line more than most editors do.
- Each `run` and each `check` of the file is a claim. A `run` expects an instance, a `check` no
  counterexample; `expect 0` and `expect 1` say otherwise.
- A claim bears the name of its command: `EndsOnce` for `check EndsOnce`, `Again` for `Again: check
  EndsOnce`, `Story` for `run Story { ... }`. A command without a name, `check { ... }`, is checked
  like any other, but nobody can ask about it by name.
- Several commands may state one claim, such as `check EndsOnce for 4` and `check EndsOnce for 8`. It breaks when one
  of them breaks it; else it has [no verdict](#no-verdict) while one of them has none.
- An assertion that no command checks is an error: it was never asked, and would look like one that
  held.
- Where a `CONCEPT.proposed.als` waits for the owner's [acceptance](acceptance.md), its claims are the ones checked.

## The sentence of a claim

A claim quotes the sentence of the entry that it states, in the comment lines right above it: above
the assertion that a `check` names, else above the command.

- The comment lines are those that begin with `--` or `//` and touch the declaration, with no blank
  line or other text between. A block comment, `/* ... */`, holds no quotation.
- The quotation runs from the first double quote of these lines to the last one. The marks of the
  comment are taken out and the lines joined by a space, so that a long sentence may be broken over
  several lines. Double quotes inside the sentence belong to it.
- One claim quotes one sentence.

The sentence must stand in the entry, [by its words](entry.md#the-sentences). When it does not, the
claims and the entry have drifted apart, which is an error:

```console
error: claim: src/run/CONCEPT.als:23: EndsOnce states "A run ends only once.", which src/run/CONCEPT.md does not hold: the claims and the entry have drifted apart
```

When only a [proposed](acceptance.md) entry lacks it, it is a note, so that an answer of the owner fails
nothing: the proposal changes the sentence, and `CONCEPT.proposed.als` is to state the new one. A `check`
that quotes nothing gets a note too:

```console
note: claim: src/run/CONCEPT.als:23: EndsOnce states "A run ends once.", which src/run/CONCEPT.proposed.md changes: state the new sentence in CONCEPT.proposed.als
note: claim: src/run/CONCEPT.als:23: EndsOnce quotes no sentence: quote, in the comment above it, the one that it states
```

## Actions, over two moments

Claims are static: they know no time. An action is a predicate over two moments, the state before it
and the state after it, as `start` and `finish` are above. `pre` and `post` are good names for them,
since Alloy 6 keeps `before`, `after` and the prime for itself.

- What stays true whatever happens is claimed over any action, `step` above, and not over one.
- An operational principle is a `run` of a few named moments, `Story` above.
- A relation changes with `++`, which replaces a value. Under a field that is `lone`, `+` would make a
  second value impossible instead of wrong, and the claim would hold for nothing.
- `var`, the prime and the operators of time, `always`, `eventually`, `after`, `before`,
  `historically`, `once`, `until`, `releases`, `since`, `triggered` and `;`, are errors, each with its
  line, wherever they stand. Alloy accepts the operators without any `var`, where they do not mean
  what their author meant. The claims of that file are then not checked.

```console
error: claim: src/run/CONCEPT.als:14: static: `after`: claims know no time: state an action as a predicate over two moments, `pred act[pre, post: State, ...]`
```

## The checks

Beside the file's own claims, four-loops derives four checks from its declarations. Nobody writes
them.

| Check | Subject | Passes when | Runs |
|---|---|---|---|
| consistent | the claims as a whole | an instance satisfies every fact | one; when none fits the scope, one more at `confirm_scope`; when there is none there either, one or two for each fact, at the same scopes, to find those that conflict |
| not vacuous | each signature that may be empty, each field, each function without parameters | some instance has it non-empty | one for all; one per subject only when that one finds nothing |
| | each predicate with parameters that no `run` names | some values satisfy it | one per predicate |
| distinct | each pair of fields, functions without parameters or subset signatures of the same type | some instance gives them different values | none for a pair that an earlier instance told apart; then one per round, until no instance separates any pair that is left |
| independent | each field, and the extent of each subset signature | it can change while every other stays, but for the fields of a subset signature, which go with its atoms | one per subject |
| asserted | each `run` and each `check` of the file | it finds what it expects | one each, at its own scope |
| | each assertion that no `check` names | never | none |

- The derived checks run at the scope that [the settings](settings.md) give, 3 by default. One that
  fails there is tried again at `confirm_scope`, 5 by default, and fails only if it still does,
  since a small scope may lack the atoms that would let it pass.
- The scope of the file's own commands is taken as written, and only a `run` shows that it is too small. A
  `check` whose scope leaves nothing to try, such as `check EndsOnce for 0`, finds no counterexample, and
  passes without a word.
- A **consistency check that fails stops the rest**: with no instance at all, every other verdict
  would be empty. It names facts that no instance satisfies together at either scope, each of them needed. The declarations, and the
  facts that stand after one in braces, hold throughout and are not named:

  ```console
  error: claim: src/shelf/CONCEPT.als: consistent: the claims: no instance satisfies every fact up to scope 5; with the declarations, these conflict: src/shelf/CONCEPT.als:5 some Shelf; src/shelf/CONCEPT.als:6 no Shelf
  ```

  Where no fact is needed, it ends in `the declarations alone allow none`. When the search for these facts passes
  `timeout`, it may name more than are needed, or say `which facts conflict was not found in time`.
- A failure of *distinct* means that one idea is declared twice: keep one of the two declarations.
- **An action that can never happen** makes every claim about it hold for nothing, which is why a
  predicate is checked too. One that a `run` names, as `run finish for 6` does, is left to that
  command and to its scope: a story of six moments does not fit in five. A predicate that a `run`
  only uses in its block is not named by it. To say on purpose that a predicate can never hold, write
  `run <name> expect 0`.
- Alloy cannot search for the values of some predicates that a `check` may use, such as one that
  quantifies over sets. A note then names the predicate and gives Alloy's reason; every other check
  goes on, and nothing fails.
- A pass of *independent* means **not shown derivable**: a subject that a fact fixes only beyond the
  scopes may still pass. A failure means that the other declarations fix the subject: it belongs in
  a function, or the fact that fixes it says too much. Each atom of `sig Lent in Book { to: one Reader }` has a
  reader, which fixes nothing: a book is lent, or no longer is, together with its `to`.

## How a finding is written

A check that fails is an error, and one without a verdict a note. After the path, and the line of a
claim or of a predicate, come the check, its subject and what was found:

```console
error: claim: src/run/CONCEPT.als:9: not vacuous: start: nothing satisfies it up to scope 5, so that every claim about it holds for nothing; where that is meant, `run start expect 0` says so
```

Claims that Alloy refuses, because they do not parse or because a command asks for what Alloy cannot
run, are one error, which holds the line and the column that Alloy gives; no check of that file then
has a verdict:

```console
error: claim: src/run/CONCEPT.als:4:21: The name "Wrok" cannot be found.
```

A module that is not in Alloy's own library is refused at the line that opens it, by the name that stands there:

```console
error: claim: src/shelf/CONCEPT.als:1:1: claims open no module but those of Alloy's own library, and `loan` is not one of them
```

Where a message of Alloy names the file, it gives the path of the claims from the project's root.

Where a word that Alloy keeps for itself, such as `since`, `set` or `open`, stands as a name, the finding names the
word before it gives Alloy's message, which says only which marks could stand there:

```console
error: claim: src/loan/CONCEPT.als:4:12: `since` is a word that Alloy keeps for itself: choose another name. Alloy says: There are 1 possible tokens that can appear here: }
```

A carriage return alone is one too, or another separator of lines, at the line and the column where a reader finds it:

```console
error: claim: src/shelf/CONCEPT.als:2:10: a carriage return alone, where Alloy ends the line: write a newline, or remove it
error: claim: src/loan/CONCEPT.als:7:18: the character U+2028, where Alloy ends the line: write a newline, or remove it
```

What Alloy finds odd in claims that it accepts is a note, in its own words, with the place that it gives: a variable
that nothing uses, or a term that is always empty. Here the state is left out before `outcome`, where
`s.started.(s.outcome)` was meant. The assertion holds, but for nothing, and only the note tells:

```alloy
assert NoneStartedHasEnded { all s: State | no s.started.outcome }
check NoneStartedHasEnded for 4
```

```console
note: claim: src/run/CONCEPT.als:33:57: Alloy warns: The join operation here always yields an empty set. Left type = {this/Run} Right type = {this/State->this/Run->this/Outcome}
```

A command without a verdict reads so:

```console
note: claim: src/run/CONCEPT.als:23: asserted: EndsOnce: undecided: a command passed its deadline of 60 s
```

## A claim that breaks

A claim that breaks shows its sentence and the case that breaks it. Without `and no pre.outcome[r]`
in `finish`, a run may end twice:

```console
error: claim: src/run/CONCEPT.als:23: EndsOnce breaks: "A run ends once."
  pre = State$1, post = State$2, r = Run$0
  State$1: started Run$0; outcome Run$0 -> Failed$0
  State$2: started Run$0; outcome Run$0 -> Done$0
  Run$0: work Work$0
  State$0: started nothing; outcome nothing
  Work$0, Done$0, Failed$0, Interrupted$0
  four-loops question ask <id> --claim run.EndsOnce
```

- The first line names the assertion, or the `run`, by its line.
- Then come the variables of the claim, with their values. An assertion that begins with `some` has
  none to show, and then this line is left out. Several values, or none, stand in braces:
  `{Run$0, Run$1}`.
- Then comes a line for each atom that a variable names, in that order: its subset signatures, `in
  Lent`, then each of its fields, with `nothing` for an empty one. The atoms that no variable names
  follow in the same way, and at last, on one line, those that have neither field nor subset.
- No atom is left out, since any of them may be what breaks the claim. In `all b: Book | lone of.b`, which says that a
  book is lent once at most, no variable names the two loans of the book. In `all s: State - last | s.done in
  s.next.done`, which says that what is done stays done, none names the moment after `s`. Some atoms may therefore have
  no part in the case: `State$0` here is only a moment that Alloy added to fill the scope.
- The last line is the command that puts the case to the owner [as a
  question](questions.md#a-claim-that-breaks). It names the concept by the last part of its folder or, where that
  names another concept or several, by the whole folder, `src/run.EndsOnce`. A claim without a name has
  no such command: the line says how to name it.

A `run` that should find nothing, `expect 0`, shows what it found in the same way.

A `run` that finds no instance has no case to show. Its lines give the scope at which nothing was found, and
what to do. `Story` names three moments, so that nothing satisfies it `for 2`:

```console
error: claim: src/run/CONCEPT.als:30: Story breaks: "After a piece of work is started as a run, and the run ends, whoever asks later is told how it ended"
  nothing satisfies it at its scope, `for 2`
  raise the scope, to at least one atom for each moment that it names, or mend the action that forbids one of its steps
  to ask the owner instead, write the case and its two endings in case.toml: four-loops question ask <id> --claim run.Story < case.toml
```

The scope is nearly always what is wrong: write `for 4`, or `for 2 but 3 State`. A `run` that still finds nothing then
tells a story that the actions forbid. The owner is asked only when nobody but them can say whether it should happen,
and [the case](questions.md#a-claim-that-breaks) is then yours to tell.

A `check` that ends in `expect 1` says that its assertion is false, and wants a counterexample. When it finds none, its lines say
so, as here for `check EndsOnce for 4 expect 1`:

```console
error: claim: src/run/CONCEPT.als:23: EndsOnce breaks: "A run ends once."
  the assertion holds at its scope, `for 4`, where a counterexample was expected
  remove `expect 1`, or mend the assertion
  to ask the owner instead, write the case and its two endings in case.toml: four-loops question ask <id> --claim run.EndsOnce < case.toml
```

A claim that breaks is an error until a question about it is asked. While that question is open the
check says that it awaits the owner, and does not fail for it:

```console
awaiting the owner: claim: src/run/CONCEPT.als:23: EndsOnce breaks: "A run ends once.", asked in run-ends-once
```

Once the question is answered or withdrawn, a claim that still breaks is an error again.

## Claims across concepts

Some sentences cannot be kept by one concept alone. The entry of *Trash* says "What is restored is as it was", and
whether the albums of a restored picture are as they were depends on what the code that joins *Trash* to *Album* does
with them. Such a sentence is claimed in the file `TIES.als`, named after what ties the concepts together, in the folder
that [the settings](settings.md) name `syncs`, beside that code. A project has one such file or none, and a `TIES.als` that
lies anywhere else is not read; a project [without walls](settings.md#words-without-walls) names no such folder, and so has
none. The file awaits nobody's acceptance: only the sentences that it quotes are the owner's. All that this page says of a
file of claims holds for it too, but for what follows.

- **It opens the claims of the concepts**, each by its folder below `concepts`. Each part of that path begins with a
  capital there, and `_` stands for `-`: the claims of `src/album` are opened by `open Album as A`, which then calls their
  signature `Picture` `A/Picture`, and those of `src/kept/trash-can` by `open Kept/Trash_can as T`. So the
  folder `run` can be opened, though `run` is a word that Alloy keeps for itself. A folder cannot where this gives no
  name of Alloy's, as for `int`, `string` and `2024`. Of two folders that give one name, such as `kept-trash` and
  `kept_trash`, only one is opened, without a word. A concept without claims has nothing to open.
- Where a `CONCEPT.proposed.als` waits for the owner, it opens that one. `four-loops accept` tries the claims of the
  concept alone, and `check` those of `TIES.als` too.
- **The checks are those of any claims**, made of what the file itself declares. What it opens is not checked again there: its
  own concept is. The facts of what it opens hold in it, so that it may be at odds with one of them. The finding then names
  the facts of `TIES.als` that conflict or, where none of them is needed for it, says where else to look:

  ```console
  error: claim: src/syncs/TIES.als: consistent: the claims: no instance satisfies every fact of this file and of those that it opens up to scope 5; the declarations allow none, or a fact of what it opens
  ```

- **The sentence of a claim stands in the entry of some concept**, and nothing says in which. One that no entry holds is an
  error, and one that only a proposal changes is a note:

  ```console
  error: claim: src/syncs/TIES.als:21: AsItWas states "What is restored is as it once was.", which no entry holds: the claims and the entries have drifted apart
  note: claim: src/syncs/TIES.als:21: AsItWas states "What is restored is as it was.", which src/trash/CONCEPT.proposed.md changes: state the new sentence in TIES.als
  ```

- **A claim that breaks is an error until it holds.** No question is asked of it, since the code that joins the concepts may be
  wrong where each entry is right: `question ask --claim` takes the claims of a concept alone. The case shows the
  things of each concept, under the name by which the file opens it, and its last line says where to look:

  ```console
  error: claim: src/syncs/TIES.als:21: AsItWas breaks: "What is restored is as it was."
    a = A/State$2, b = A/State$1, c = A/State$1, x = T/State$2, y = T/State$1, z = T/State$2, i = T/Item$2
    A/State$2: holds A/Album$0 -> A/Picture$0, ...
    ...
    look first at the code that joins these concepts, then at what this file says of that code; where the doubt is what one of them means, ask the owner about that one
  ```

- A `run` that finds nothing has no case, and blames no code. Its scope may be too small. Where it leaves out what the
  code does, to show that a promise then breaks, nothing in the file needs what was left out:

  ```console
  error: claim: src/syncs/TIES.als:29: WithoutLeaves breaks
    nothing satisfies it at its scope, `for 1`
    raise the scope, to at least one atom for each thing that it names; where it leaves out what the code does, to see a promise break, no promise here needs that, or something else in this file says it too
  ```

- What it cannot open is refused, with the names that it can. A word that is gone from a concept's claims is an error at the line of `TIES.als`
  that uses it; claims that Alloy refuses are an error of their concept, and of `TIES.als` where it opens them:

  ```console
  error: claim: src/syncs/TIES.als:3:1: claims open no module but `Album`, `Trash` and those of Alloy's own library, and `trash` is not one of them
  error: claim: src/syncs/TIES.als:31:20: The name "T/delete" cannot be found.
  error: claim: src/syncs/TIES.als: in `Trash`, which it opens: The name "Itme" cannot be found.
  ```

Nothing compares the file with the code of which it speaks: whoever changes that code changes the file. [How to write
one](../how-to/state-a-claim.md#claim-what-several-concepts-keep) is shown on *Album* and *Trash*.

## No verdict

Some claims are neither kept nor broken: the check then says `undecided`, and [its exit
status](commands.md#exit-statuses) is 3 when it finds no error.

- A command passed its deadline, `timeout` in [the settings](settings.md). The other commands still
  run, unless it is that of the check *consistent*, which ends the others; after the fourth that passes it, four-loops gives up on the file, and says so in place of its
  verdicts. The other concepts are checked all the same.
- Java stopped before it answered. The note quotes the last lines that it wrote.
- There is no Alloy to ask: no jar of Alloy 6.2, no Java, or a folder of the optimised solver that is none
  ([environment](environment.md)).

## The solver

- Alloy runs in one JVM for all the files that must be checked, one after another; only a command
  past its deadline, or a full memory, makes four-loops start it again. The line `claims:` of
  `check --fresh` names the solver that ran, and whether its native library was optimised ([speed up
  Alloy](../how-to/speed-up-alloy.md)). When the solver of the settings does not load, SAT4J,
  slower, runs in its place, and a note says so.
- Pardinus's symbolic bounds, which Alloy 6.2 adds to every field and which make it quadratic in the
  number of relations, are off ([why Alloy is slow or fast](../why/why-alloy-is-slow-or-fast.md)).

## The cache

The verdicts on a file are kept in [the user's cache](environment.md), under a digest of all that
decides them: the text of the claims, the settings, the code of the checks, the jar and the solver; for `TIES.als`,
the claims of the concepts that it names too.
They hold lines and no path, so that the same text has the same verdicts wherever it lies. A check in
which nothing of this changed starts no JVM, in any worktree or clone. `four-loops check --fresh` asks
Alloy again. The verdicts on a file are not kept when a command that passed its deadline left one of them
missing, nor when the search for the facts that conflict stopped at its deadline, nor when SAT4J ran in
place of the solver that the settings name.
