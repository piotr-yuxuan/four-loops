# Retire a name

This guide retires a name for good: a ruling records the old name and its replacement; once the
owner accepts it, the hook tells an agent that names a new item with it, and the sweep lists every
occurrence left; both refuse it once the rule is raised.
You then clear that residue, and accept into the baseline, for now, what cannot go yet.

You need an open store. If the name is also a concept of the specification, renaming it there
needs a JDK 17 or later and the Alloy 6.2 jar named by `FOUR_LOOPS_ALLOY_JAR`.

## Propose the ruling

```console
$ four-loops decision new --id L4 --title "Member replaces patron" --retire Patron=Member
adopted decisions/L4.toml
```

A proposed ruling retires nothing yet. The owner accepts it at a terminal
([Have a meaning accepted](have-a-meaning-accepted.md)):

```console
$ four-loops decision accept L4
L4: Member replaces patron

It retires the name `Patron`, for `Member`.
...
> Yes. We have said member since the new desk opened.
adopted decisions/L4.toml
```

- Repeat `--retire` for several names; `--retire Patron` alone retires a name with no
  replacement.
- A retired name matches whole words of a name, whatever its case and separators, its last word
  also in the plural: `Patron` catches `PatronCard`, `find_patrons` and `PATRON_LIMIT`, but not
  `patronage`.

## What is told from now on

- The hook advises on an edit that adds an item named with the retired name, and names the
  replacement and the ruling:

  ```text
  four-loops: src/book.rs:2: `find_patron` uses `Patron`, which L4 retired for `Member`: name it with `Member`.
  ```

- It says so too when the name is brought into a file that `code.toml` lists under `[words] paths`.
- The sweep lists every occurrence already there:

  ```console
  $ four-loops sweep
  advice: docs/guide.md:3: `Patron` was retired for `Member` by L4: use the current name.
  advice: src/loan.rs:20: `patron_of` uses `Patron`, which L4 retired for `Member`: name it with `Member`.
  passed: 0 violations, 0 in the baseline
  ```

To have the name refused, add the rule to `.concepts/four-loops.toml` on an open store, and adopt it.
The hook then refuses the edit, and the sweep prints `error:` and fails:

```toml
[rules]
refuse = ["retired"]
```

To have documents checked as well as the names of Rust items, set `paths` in the table
`[words]` of `.concepts/code.toml`, which may change in either state, then run
`four-loops adopt .concepts/code.toml`:

```toml
[words]
paths = ["docs/**/*.md", "README.md"]
```

## Rename the concept in the specification

If the retired name is a declaration of the specification or the concept of an English entry,
change the specification under the same ruling, best before the owner accepts it, so that they read
both at once, as [Change the specification](change-the-specification.md) shows: rename the declaration, redraft
its entries, and rename the concept's table in `code.toml`, here `[concept.Patron]` to
`[concept.Member]`.

## Clear the residue

Rename what the sweep lists, and run it again until it lists nothing.

- In Rust files the sweep judges names: those of items, and of the fields, variants, parameters and
  local variables inside them, for which it only ever advises. Search comments and strings yourself,
  with `git grep -n -i patron` for instance.
- Where a home in `code.toml` names a type that you renamed, rename it there too.

## Accept what must stay for now

Some residue cannot go yet, such as a public function that callers outside the project still
use. Once the sweep lists nothing else, the owner accepts what is left into the baseline, on an
open store, and reads the change to `.concepts/baseline.toml` before committing it:

```console
$ four-loops sweep --write-baseline
adopted baseline.toml
passed: 0 violations, ... in the baseline
```

`--write-baseline` accepts every current violation, which is why it comes last, and the hook
refuses it to agents. It leaves out the names inside items, and the words to avoid outside their
concept's files: those are only ever advice, and the sweep goes on printing them. When the residue finally goes, the sweep reports its entry as stale, and
`four-loops sweep --prune` removes it.

The ruling stays: a retired name is told for good, so that it cannot come back from an old
branch, a document or an agent's habits.

See [the hook](../reference/hook.md) for how names split into words, and
[words and names](../explanation/words-and-names.md) for why retirements hold for good.
