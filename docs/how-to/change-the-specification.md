# Change the specification

This guide changes what the project's concepts mean: it proposes the ruling that authorises the
change, changes the Alloy specification under that ruling, then redrafts the entries that the
change leaves out of step, until nothing is left but the owner's acceptance.

You need an open store, a JDK 17 or later and the Alloy 6.2 jar named by
`FOUR_LOOPS_ALLOY_JAR`. If `four-loops check` ends with `the store is frozen`, the owner opens
it first ([Freeze the store while plans are executed](freeze-the-store.md)).

## Before a plan is built

A plan that needs a concept change makes it before it is built, not through a difference
recorded while it is built:

1. The store is open.
2. The plan declares its concept changes: the rulings that it needs, and the declarations that
   it adds, changes or removes.
3. The owner approves the plan.
4. The ruling is proposed, the specification changed citing it, and the entries redrafted, as
   the sections below show, until `four-loops check` only awaits the owner, who accepts them
   ([Have a meaning accepted](have-a-meaning-accepted.md)).
5. `four-loops freeze` freezes the store, and refuses one that does not pass its check.
6. The plan is built. A need that its code finds meanwhile is a difference, in one of its two
   roles ([Record a difference](record-a-difference.md)), never a change of the specification.

## Propose the ruling

```console
$ four-loops decision new --id L2 --title "A loan falls due on a day" --text "Every loan has one due day."
adopted decisions/L2.toml
```

The ruling is recorded as `proposed`. The specification may follow it at once, so that Alloy checks
the draft and the owner reads it before they accept it. An open question authorises nothing.

## Change the specification

Whoever writes the change cites the ruling on the line above each fact or assertion that states
it: `--@ four-loops/decision: L2`.

**As the owner, by hand.** Edit the concepts' files, `.concepts/<concept>.als`, adding a file
for a new concept, then adopt them with the ruling:

```console
$ four-loops adopt --decision L2
adopted day.als
adopted loan.als
```

`adopt` refuses a specification that fails Alloy's checks, and names the failure:

```console
$ four-loops adopt --decision L2
four-loops: the specification does not pass its checks:
distinct: onLoan and lent: no instance tells them apart, up to scope 5: one concept is defined twice
```

Correct the file and adopt again, or give up the edit with
`four-loops restore .concepts/loan.als`.

**As an agent.** The hook refuses edits of `.concepts/`. Write the whole new file outside the
store, then pass it on standard input: `write` adopts it in the same step, and puts the old file
back when the adoption is refused.

```console
$ four-loops write .concepts/day.als --decision L2 < day.als
adopted day.als
$ four-loops write .concepts/loan.als --decision L2 < loan.als
adopted loan.als
```

Each file must pass the checks with those already there, so a new concept comes before the one that
names it. A heredoc, `four-loops write .concepts/loan.als --decision L2 <<'EOF'`, works as well: the hook
leaves its body alone.

## Read the check's findings

```console
$ four-loops check
error: translations: Day has no entry: write `day.en-GB.md` beside `day.als`, or mark it `--@ four-loops/aux`
error: translations: loan.en-GB.md is out of step with the specification: redraft it, then `four-loops adopt loan.en-GB.md`
...
alloy: ...
...
failed: the store is open
```

`adopt` has already refused any failure of Alloy's checks, so what is left concerns the
translation:

- *out of step*: a declaration that the entry translates changed, or a fact or assertion that
  names one of them, since the entry was last approved;
- *has no entry*: a new signature or parameterless function needs an entry, or the
  annotation `--@ four-loops/aux` above it if it is a helper that people need not read about;
- *awaiting the owner*: the owner has not accepted the specification as it is. Leave it for last;
- *translates `X`, which the specification does not declare*: the entry names a declaration that
  the change removed or renamed.

## Redraft the entries

Edit each entry that is out of step until it says what the specification now says, and write an
entry for each new concept, beside its file. Cite the fact or the assertion that states each rule
that the entry restates, by name: `adopt` and `write` advise of those of its pair's file that it
never names. Then approve them:

```console
$ four-loops adopt loan.en-GB.md day.en-GB.md
adopted day.en-GB.md
adopted loan.en-GB.md
```

- An agent writes an entry as it writes the specification:
  `four-loops write .concepts/loan.en-GB.md < loan.en-GB.md`.
- An entry that still says the right thing needs no edit: naming it, as in
  `four-loops adopt member.en-GB.md`, approves it again.

## Check again

```console
$ four-loops check
awaiting the owner: authorised: the specification follows L2, and the owner has not accepted it as it is: ask them to run `four-loops decision accept L2` at a terminal
...
awaiting the owner: the store is open
```

Nothing is left but the owner's answer, `four-loops decision accept L2`
([Have a meaning accepted](have-a-meaning-accepted.md)), after which the check passes. Commit the store. For review, `four-loops diff` shows the change by meaning
([Review a plan with the kernel diff](review-with-the-diff.md)).

## Settle what the ruling answers

If the ruling answers an open question, record that once the owner has accepted it:

```console
$ four-loops decision settle Q1 --by L2
```

An earlier ruling that this one replaces is named when this one is proposed, `--supersedes L1`, and
gives way when the owner accepts it. A draft that they decline goes with
`four-loops restore --accepted`, which brings back the specification that they accepted last.

See [commands](../reference/commands.md) for every option, [the store](../reference/store.md)
for how an entry's fragment is defined, and [the formal checks](../explanation/formal-checks.md)
for what each of Alloy's verdicts means.
