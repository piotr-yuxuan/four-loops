# Why Alloy is slow, or fast

**With the changes on this page, a check of 41 questions on a real project took 12.5 seconds in place of 53.7, with the same verdicts; and a check with nothing new
starts no solver at all.** four-loops takes this trouble because a check that takes a minute is run once a day, and one that takes seconds is run at each change. If yours is
slow, [Speed up Alloy](../how-to/speed-up-alloy.md) says what to do.

```mermaid
flowchart LR
  file["CONCEPT.als"] --> kept{"Was this text<br/>asked before?"}
  kept -->|yes| answer["The verdict kept:<br/>no Java starts"]
  kept -->|no| translate["Alloy translates it<br/>into one large formula"]
  translate --> solve["MiniSat searches it<br/>to the end"]
  solve --> verdict["A verdict, kept<br/>for the next time"]
```

## The translation: bounds that nobody needs

- **Alloy 6 can speak of time, and pays for it even where nobody does.** For each field it keeps a description of the values that the field may take, and copies those of all the
  others for each. The work grows as the square of the number of fields.
- **four-loops turns that off while it translates**, by an internal switch of Alloy that the parser alone needs. On made-up definitions of 100 concepts, one check went from 4,866
  ms to 330, and to 84 with the solver below.
- **Your claims cannot be harmed by it**, since they cannot speak of time: four-loops refuses `var`. For the one question that it asks with a `var` of its own, whether a field is [independent of the
  others](what-a-claim-is-worth.md#what-four-loops-asks-without-being-told), it also turns off the shortcut that would go wrong.

## The solving: libraries built without care

- **The solvers that Alloy 6.2 carries were compiled without optimisation** ([reported upstream](https://github.com/AlloyTools/org.alloytools.alloy/issues/352)).
- **The cost falls on claims that hold**, since every case must be tried. A claim that breaks is quick: the solver stops at the first case.
- **`make natives` compiles MiniSat properly**, once for a machine, on Linux.

| The whole check of one real project, busy laptop | Alloy's time |
|---|---|
| Alloy 6.2 as released | 53.7 s |
| Bounds off, the solvers of the jar | 55.6 s |
| Bounds off, MiniSat optimised | 12.5 s |

The project had 58 kinds of things, too few to gain by the first change. For small claims, such as those of four-loops itself, the optimised solver saves some tenths of a second.

**Alloy replaces a library that it cannot load by a slower solver, without a word.** four-loops says so in a note, and the line `claims:` of `four-loops check --fresh` names the solver that ran.

## Starting Java as seldom as possible

- **A Java machine needs a quarter to half a second to wake.** `check` starts at most one, and puts to it all the questions of one concept, then those of the next, and at last those [across concepts](../reference/claims.md#claims-across-concepts).
- **Verdicts are kept under a digest of all that could alter them**: the text, the settings, the jar, the solver, the code of the checks. The place of the file is not in it, so
  that a claim checked in one worktree need not be checked again in the next.
- **An answer that was not reached in time is never kept.**

## Never at an edit

[The hook](../reference/hook.md) runs before every edit of an agent, and must not be felt, so it never asks Alloy. The price is that an agent whose proposal breaks a claim hears of
it only at its next `four-loops check`. That is soon enough, since a proposal counts for nothing until you accept it.

## The largest lever is the scope

The scope is the number of things of each kind that Alloy may put in a world. One more of each multiplies the worlds. On one claim of a real project, with Alloy as released:

| Scope | 3 | 4 | 5 | 6 |
|---|---|---|---|---|
| Seconds | 0.4 | 1.9 | 10 | 60 |

So give each claim the smallest scope that has room for [the story that would break it](what-a-claim-is-worth.md#there-is-none-up-to-four).
