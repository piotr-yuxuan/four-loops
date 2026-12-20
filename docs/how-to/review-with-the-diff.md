# Review a plan with the kernel diff

This guide uses `four-loops diff` twice in a plan's life: once the concept changes that the plan
needs are made, before the plan is built, to record them in the plan; and in its review, to show
the change of meaning that it made, so that whoever approves it reads a change of concepts as
such rather than as a change of files.

You need git, a JDK 17 or later and the Alloy 6.2 jar named by `FOUR_LOOPS_ALLOY_JAR`, since the
diff reads the specification with Alloy, and the revision that the plan starts from.

## Read the diff

`four-loops diff <revision>` compares the store at a git revision with the work tree, changes
not committed included, and prints the change by meaning in Markdown:

```console
$ four-loops diff main
# Concepts changed since main

## Specification

- added sig `Day`: sig Day {}
- changed sig `Loan`: sig Loan { book: one Book, member: one Member, due: one Day }
  - it was: sig Loan { book: one Book, member: one Member }

## Translations

- added day.en-GB.md: A day of the calendar.
- changed loan.en-GB.md: One book lent to one member, due back on one day (L2).
  - it was: One book lent to one member.

## Decisions

- added L2: Ruling Accepted, A loan falls due on a day

## Homes

- added Day: Day
```

Each line says what was added, changed or removed: declarations of the specification by kind and
name, with their whole text, and the former one below a change; entries, with their summary; decisions, differences and homes, by
identifier or concept. A section with nothing to say is left out, and a section `State` appears
when the store was opened or frozen. A revision that git does not know exits with status 2.

## Record the concept changes before the plan is built

A plan that needs concept changes makes them before it is built, not through differences
recorded while it is built:

1. While the store is open, declare in the plan the concept changes that it needs, the rulings
   and the declarations added, changed or removed, and answer the questions that it raises.
2. Once the owner approves the plan, make those changes: propose the rulings, change the
   specification and redraft the entries, then have the owner accept them, until `four-loops check`
   passes ([Change the specification](change-the-specification.md)).
3. Put the diff since the plan's starting point in the plan, under its concept changes. `sed`
   demotes the diff's headings below the plan's own:

   ```console
   $ four-loops diff main | sed 's/^#/##/'
   ```

4. Freeze the store, then build the plan
   ([Freeze the store while plans are executed](freeze-the-store.md)).

## Show the kernel diff in the review

Once the plan is executed, print the diff from the commit where the plan began, and put it in
the review:

```console
$ four-loops diff "$(git merge-base main HEAD)"
# Concepts changed since 6f98759...

## Decisions

- added Q2: OpenQuestion Open, Can a member reserve a book on loan?

## Differences

- added fines-round-down: CodeDefect, Acknowledged: Fines round down to the day in the code.

## Homes

- changed Loan: Loan, DueDay
```

The merge base leaves out what `main` gained in the meantime, which `four-loops diff main` would
show reversed. Read the diff against the plan:

- every declaration, entry and ruling in the diff is one that the plan declared; any other
  is a change of meaning made without being declared, a finding whatever the tests say;
- each home added claims a type for the right concept;
- each open question and difference recorded while the store was frozen awaits the owner, who
  acknowledges it with `four-loops ack` and then settles, closes or keeps it
  ([Record a difference](record-a-difference.md));
- each ruling that is proposed awaits their acceptance
  ([Have a meaning accepted](have-a-meaning-accepted.md)).

Run `four-loops sweep` in the review as well: the hook judged only what each edit added, and the
sweep finds residue anywhere in the tree, in files that the plan did not touch included.

See [commands](../reference/commands.md) for `diff`, and
[the four loops](../explanation/the-four-loops.md) for where outlines and reviews sit among the
loops.
