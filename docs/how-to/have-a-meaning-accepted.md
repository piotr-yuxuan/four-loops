# Have a meaning accepted

This guide takes one meaning from a draft to the owner's word: an agent, or anyone, proposes a
ruling and drafts the specification that follows it; the owner reads both and accepts them, in
their own words, or not. It is the one moment when the owner is asked for something, so the draft is
made ready first.

You need an open store, and what `four-loops check` needs: a JDK 17 or later and the Alloy 6.2 jar
named by `FOUR_LOOPS_ALLOY_JAR`.

## Prepare it, as the one who proposes

1. **Find what is in doubt.** Give the concept's entry, and nothing else, to a reader who has not
   followed the discussion, a fresh session of an agent for instance. Ask what they would not know
   how to decide.
2. **Say it in sentences that can be false.** "A book is lent to one member at a time" can be. "A
   loan is a relation between a book and a member" cannot, and settles nothing.
3. **Propose the ruling**, and draft the specification and its entry under it. Alloy checks the draft
   before it is recorded ([Change the specification](change-the-specification.md)):

   ```console
   $ four-loops decision new --id L2 --title "A loan falls due on a day" --text "Every loan has one due day."
   adopted decisions/L2.toml
   $ four-loops write .concepts/day.als --decision L2 < day.als
   adopted day.als
   $ four-loops write .concepts/loan.als --decision L2 < loan.als
   adopted loan.als
   ```

   A loan now names `Day`, so the file that declares it comes first. Where the ruling replaces an earlier one, add `--supersedes L1`.
4. **Give the owner one small case**, with names and numbers, and ask what should happen: "Ana
   borrows a book on Monday and has not returned it on Friday. Is it late?" Ask before saying which
   answer you would recommend: a recommendation read first is easily agreed with.

## Accept it, as the owner

At a terminal, in the project:

```console
$ four-loops decision accept L2
L2: A loan falls due on a day

Every loan has one due day.

The specification follows it. Since the last one that you accepted:

# Concepts changed since 3f1c9ab

## Specification

- added sig `Day`: sig Day {}
- changed sig `Loan`: sig Loan { book: one Book, member: one Member, due: one Day }
  - it was: sig Loan { book: one Book, member: one Member }
...

`git diff 3f1c9ab -- '*.als'` shows every line that changed, comments included.

Your words accept it, and the record keeps them. An empty line changes nothing.
> Yes. A loan without a due day is a gift.
adopted decisions/L2.toml
```

Answer in your own words, and say why if you can: they are kept in the record, where the next reader
finds them. `Yes` is enough for the command, and says little in a year. Then commit `.concepts/`.

Your acceptance is of the specification as you were shown it. When it changes afterwards, even by a
comment, the store awaits you again, and the same command shows what is new.

## Decline it

Do nothing, or press Enter: the ruling stays proposed. Say what is wrong, and whoever proposed it
puts the former specification back, with its entries, and withdraws the ruling. The store then passes,
with nothing more for you to do, since the former specification is one that you accepted:

```console
$ four-loops restore --accepted
the specification and its entries are back as at 3f1c9ab
adopted day.als, removed
adopted day.en-GB.md, removed
adopted loan.als
adopted loan.en-GB.md
$ four-loops decision settle L2
adopted decisions/L2.toml
```

To keep the good half of a draft, change the files with `four-loops write`, under the same ruling or
another, and ask again.

## While the owner is away

A store whose draft waits for the owner does not fail. `four-loops check` says so, with a status of
its own, 4:

```console
$ four-loops check
awaiting the owner: authorised: the specification follows L2, and the owner has not accepted it as it is: ask them to run `four-loops decision accept L2` at a terminal
...
awaiting the owner: the store is open
```

An agent commits the draft on its branch and goes on with what does not depend on the answer. It
does not cite another ruling, or settle this one, to make the check pass: the check asks whether the
owner accepted the specification as it is, so neither helps. Merging and freezing wait for a pass.

## Which record to write

| What you have | Record |
|---|---|
| an answer to propose, on what a word means | a ruling, `four-loops decision new` |
| a question, and no answer to propose | an open question, `--kind open-question` |
| code and concept that disagree | a difference ([Record a difference](record-a-difference.md)) |

A frozen store records all three. A ruling proposed there can be accepted there too; the
specification follows it once the owner opens the store.

See [the store's records](../reference/store.md#decisions) for every field, and
[integrity](../explanation/integrity.md#who-accepts) for why the owner answers at a terminal, and for
what that can and cannot prevent.
