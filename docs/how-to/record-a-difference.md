# Record a difference between code and specification

This guide records a known difference between what the code does and what the specification
says, with its class and its disposition, keeps the record valid while the difference lasts, and
closes it once the code or the specification has caught up.

You need a store that defines the concepts concerned: `--concept` takes the concept of an English
entry or a name that the specification declares, of the root's store or of a domain's. Recording
works in either state of the store; closing needs an open store.

## Choose the role, the class and the disposition

A difference plays one of two roles. Either the code cannot or should not follow the concept
yet, and the work goes on; or the concept itself is wrong, and neither side is fixed silently:
the difference cites an open question or a ruling, and the specification changes later,
through a ruling, once the store is open again. The class says which:

| Class | Role | When |
|---|---|---|
| `code-defect` | the code cannot or should not follow the concept yet | the code is wrong: it lags behind the specification |
| `aspiration` | the same | the specification states what the code does not do yet |
| `intended-gap` | the same | the code leaves something out on purpose |
| `definition-defect` | the concept itself is wrong | the code shows the specification to be wrong; it needs a ruling or an open question |

`four-loops difference new --help` gives each class its role, and a frozen store's refusals
name the two roles. A difference records what the code finds while it is written; a plan that
needs a concept change makes it before it is built, not through a difference
([Change the specification](change-the-specification.md)).

| Disposition | Meaning |
|---|---|
| `acknowledged` | known, with nothing decided yet; the default |
| `to-remove` | to be removed by a change of the code or of the specification |
| `accepted` | tolerated until a date, which `--until` gives |
| `permanent` | for an intended gap only |

## Record it

```console
$ four-loops difference new --id late-fee-on-undue-loans --concept Loan --class code-defect --disposition to-remove --summary "The code charges a late fee on a loan that has no due day." --evidence tests/fees.rs
adopted differences/late-fee-on-undue-loans.toml
```

- Repeat `--concept` for each concept concerned, and `--evidence` for each place where the
  difference shows: a test, a file, a review.
- A name that several stores define, such as two sibling domains' `Plan`, is given with the
  folder of the store meant, `--concept "src/lending: Plan"`: the bare name is refused then,
  and `four-loops check` reports a record that names it so.
- The identifier names the file, `.concepts/differences/<id>.toml`: a letter or a digit, then letters,
  digits, `.`, `_` or `-`. Where two branches may record differences at once, choose one that
  cannot collide, such as a slug followed by a date.
- The record is dated: `opened` is today.

## Give a defect of the definition its ruling

A defect of the definition is refused without a decision that it cites. Propose a ruling first, when
you have an answer (`four-loops decision new`), or record the question:

```console
$ four-loops decision new --id Q1 --kind open-question --title "Are two copies of one title one book?"
adopted decisions/Q1.toml
$ four-loops difference new --id two-copies --concept Book --class definition-defect --ruling Q1 --summary "The code tells copies of one title apart; the specification has no titles."
adopted differences/two-copies.toml
```

When a ruling answers the question by changing the specification, follow
[Change the specification](change-the-specification.md), then close the difference.

## Accept a difference until a date

```console
$ four-loops difference new --id renewals --concept Loan --class aspiration --disposition accepted --until 2027-03-31 --summary "Renewals are specified but not built."
adopted differences/renewals.toml
```

- `accepted` needs `--until`, a date written `YYYY-MM-DD`.
- Once that date has passed, `four-loops check` fails with
  `renewals: was accepted until 2027-03-31, which has passed`. Close the difference, or, on an
  open store, change `until` in its record and run
  `four-loops adopt .concepts/differences/renewals.toml`; an agent writes the record with
  `four-loops write` instead.
- `permanent` is refused for anything but an intended gap.

## Close it

Once the change that removes the difference is made, close it on an open store, naming that
change, a commit or a plan:

```console
$ four-loops difference close late-fee-on-undue-loans --by 3f9c2e1
```

The record stays, with the date it closed and the change that closed it.

## Acknowledge records added while frozen

While the store is frozen, `difference new` still records, and marks the record pending.
`four-loops check` warns about it, and still passes, until the owner acknowledges it:

```console
$ four-loops check
warning: records: fines-round-down awaits the owner's acknowledgement
...
passed: the store is frozen
$ four-loops ack fines-round-down
```

`ack` works in either state, and is the owner's: the hook refuses it to agents. While the store is
frozen, commit the record first: `ack` refuses one that git does not hold yet.

See [the store](../reference/store.md) for every field of a record and what the check requires
of it, and [concepts first](../explanation/concepts-first.md) for why a difference is recorded
rather than resolved silently in one direction.
