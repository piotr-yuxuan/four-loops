# Freeze the store while plans are executed

This guide freezes the concept store before plans are executed, so that the meaning of the
project's words cannot move while code is written against them, says what may still be recorded
while it is frozen, and has the owner open it again afterwards.

Freeze the store once the concept changes that the plans need are made, and before the plans
are built ([Change the specification](change-the-specification.md)). You need a store that
passes its check: `four-loops check` ends with `passed`. With a specification, `freeze` runs
that check itself, from the cache when it can, and so needs the Alloy jar. Settle first the
questions that the plans' outlines raised, and have the owner accept what is proposed: a specification
that awaits them cannot be frozen.

## Freeze it

```console
$ four-loops freeze
the store is frozen
```

A store that does not pass its check cannot be frozen, since a frozen store could not mend
what fails; the refusal lists the errors, changes not adopted included:

```console
$ four-loops freeze
four-loops: the store does not pass its check, and a frozen store could not mend it: `four-loops check` names what fails, is undecided or awaits the owner; mend it, then freeze the store
translations: loan.en-GB.md is out of step with the specification: redraft it, then `four-loops adopt loan.en-GB.md`
```

An undecided check refuses too: raise `timeout` or lower `scope` in the settings, as
`four-loops check` advises, then freeze the store.

Commit `.concepts/concepts.lock`, which holds the state, so that every clone and CI see the store
frozen.

## What may still be recorded

Agents and people may go on recording these while the plans are executed:

| Change | Command | While frozen |
|---|---|---|
| A new open question | `four-loops decision new --kind open-question ...` | recorded, pending |
| A new ruling, proposed | `four-loops decision new ...` | recorded, and awaits the owner's acceptance |
| A new difference | `four-loops difference new ...` | recorded, pending |
| A word to avoid | `four-loops write` of the entry, with one more item under `avoid` | recorded |
| A home, an operation or a path | `four-loops home add`, or `code.toml` edited and adopted | recorded |
| A stale entry of the baseline removed | `four-loops sweep --prune` | recorded |

A question that comes up during a plan is recorded, not answered by the agent that met it; when it
has an answer to propose, it records a ruling instead, and the owner may accept it without opening
the store ([Have a meaning accepted](have-a-meaning-accepted.md)):

```console
$ four-loops decision new --id Q2 --kind open-question --title "Can a member reserve a book on loan?"
adopted decisions/Q2.toml
```

Everything else waits until the store is open: the specification, the entries but for their words to avoid, a correction of a
decision already recorded, settling a decision, closing a difference, the settings, and additions to the baseline. The
refusal says so, and how the need is recorded meanwhile:

```console
$ four-loops decision settle Q2
four-loops: the store is frozen: only a new ruling, proposed, or a new open question can be recorded, or a pending record acknowledged once it is committed
Meanwhile, a need that the code finds is recorded as a difference, `four-loops difference new`, in one of two roles:
- the code cannot or should not follow the concept yet: `--class code-defect`, `aspiration` or `intended-gap`, and the work goes on;
- the concept itself is wrong: `--class definition-defect`, citing under `--ruling` a ruling recorded first with `four-loops decision new`, which proposes the answer to the owner, or with `--kind open-question` when there is none to propose; neither side is fixed silently, and the specification changes once the owner opens the store.
```

A need that the plan's code finds in the concepts is thus a difference, in one of its two roles
([Record a difference](record-a-difference.md)): a `code-defect`, an `aspiration` or an
`intended-gap` when the code cannot or should not follow the concept yet, and the plan goes on;
a `definition-defect` when the concept itself is wrong, citing the ruling or the question just recorded,
and the specification changes once the owner opens the store. A new concept is proposed, as the hook
says of a type that belongs to none.

Pending and proposed records show as warnings, and the check still passes:

```console
$ four-loops check
warning: records: Q2 awaits the owner's acknowledgement
warning: records: L5 is proposed, and awaits the owner's acceptance
...
passed: the store is frozen
```

`four-loops diff` lists the homes, the words to avoid and the records that a plan added while the store
was frozen, for its review ([Review a plan with the kernel diff](review-with-the-diff.md)).

## Open it again

When the plans are executed and reviewed, the owner opens the store, in their own shell:

```console
$ four-loops open
the store is open
```

The hook refuses `four-loops open` to agents, and tells them to ask the owner. Commit the lock.
Then, as the owner:

1. Acknowledge each pending record, `four-loops ack Q2`, and accept the rulings that you agree with,
   `four-loops decision accept L5`; both work in either state.
2. Settle the questions, `four-loops decision settle Q2 --by <ruling>`, changing the
   specification where a ruling says so
   ([Change the specification](change-the-specification.md)).
3. Close the differences that the plans removed, and keep the others
   ([Record a difference](record-a-difference.md)).

See [what each state allows](../reference/store.md) for every artefact, and
[integrity](../explanation/integrity.md) for why the store has two states.
