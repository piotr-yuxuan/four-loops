# The entry of a concept

An entry says what one idea of a project is for, in the owner's words. It is the file `CONCEPT.md`
of the concept's folder, which lies anywhere below the folder that [the settings](settings.md) name
in `concepts`. It is plain Markdown under fixed headings, so that a person writes it by hand and a
program reads it. There is no front matter.

Anyone may [propose](acceptance.md) an entry or a change of one; only the owner accepts it. What four-loops makes from it for the agents
is drawn in [the page of concepts](page.md), and [One idea, one name](../why/one-idea-one-name.md) says what it is for.

This is a whole entry:

```markdown
# Run

## Purpose

Carry out a piece of work and say how it ended, so that nobody has to guess whether it was done.

## Operational principle

After a piece of work is started as a run, and the run ends, whoever asks later is told how it ended: done,
failed with its reasons, or interrupted. A run ends once.

## State

- For each run: its work, when it started and, once it has ended, its outcome.

## Actions

- start (work): a new run of this work begins.
- finish (run, outcome): the run ends with this outcome.

## Words to use

- run
- outcome

## Words to avoid

- result: say outcome
- job: say run
- status: say outcome, once the run has ended

## What it is not

A schedule of the work to come, nor a record of what the work printed.

## Done here and nowhere else

Deciding how a piece of work ended.
```

## The name and the sections

The title, the first line that holds something, is the concept's name. Two concepts of one project
never bear the same name, whatever its case.

| Section | Holds | |
|---|---|---|
| Purpose | what the concept is for | required |
| Operational principle | the story that shows it working | required |
| State | what it keeps in mind | required |
| Actions | what can happen to it | required |
| Words to use | one word or phrase per bullet, with what it means here where that helps | may be left out |
| Words to avoid | one word or phrase per bullet, with what to say instead | may be left out |
| What it is not | what a reader could take it for | required |
| Done here and nowhere else | what no other concept does | required |
| Generic over | on what items the concept acts, when it acts on any | may be left out |

The sections come in any order. Each is there once and holds something. Their headings are written
as above, after `##`, capitals included. No other heading is read, of whatever level: a section has
no section of its own. A line that holds the name of a section and nothing else is no text of the section above it, but a
heading written wrong, such as `**State**` or `##State`. In a bullet, such as `* state`, and inside a fenced block, it is
text.

## The words

A bullet begins with `- ` or `* ` at the start of its line, and goes on over the indented lines that
follow it. Emphasis and code marks in it are dropped. A bullet has no bullet of its own.

Each bullet gives one word or one phrase, up to its first colon: letters, digits and spaces, and inside a word a hyphen, an
apostrophe, a dot or an underscore. It may stand between double quotation marks. Any other sign is refused, since
no name would ever be found to hold it, and the finding names the first one. A word such as *I/O* is written as a name
would write it, `- io`; two words, such as *result, status*, are two bullets:

```console
error: entry: src/run/CONCEPT.md:29: "result, status" holds "," where no name can: write it as a name would, or give each word its own bullet, with what to say of it after a colon
```

A **word to use** has one of these forms:

| Bullet | Meaning |
|---|---|
| `- run` | use *run* |
| `- outcome: how a run ended, which is final` | use *outcome*, which means this here: all that follows the first colon |

A **word to avoid** has one of these forms:

| Bullet | Meaning |
|---|---|
| `- job: say run` | say *run* instead |
| `- status: say outcome, once the run has ended` | say *outcome* instead, with a note: what follows the first comma |
| `- rule: a claim is to be broken, not obeyed` | nothing replaces it, and this is why it is avoided |
| `- layer` | nothing replaces it, and there is nothing to add |

## The sentences

A sentence stands in an entry when its words do, one after the other and whole, in the same case.
Line breaks, emphasis and code marks count for nothing. So `A run ends once` stands in the entry
above, and so does `After a piece of work is started as a run`, while `run ends on` does not.

## What is wrong with an entry

[`four-loops check`](commands.md#check) reads every entry, and gives all that is wrong with one at
once, each with its line:

| Problem | Its line |
|---|---|
| The text has no title, or its title is empty | the first |
| Text stands before the first section | that text's |
| A heading is none of those above | the heading's |
| A section is there twice | the second one's |
| A section holds nothing | its heading's |
| A required section is missing | the title's |
| A line holds the name of a section, and is no heading | that line's |
| A line of a section of words is in no bullet, or begins a bullet inside another | that line's |
| A bullet does not read: no word, a sign that no name holds, or nothing after the colon or the comma | the bullet's |

```console
$ four-loops check
error: entry: src/run/CONCEPT.md:1: no section "What it is not"
error: entry: src/run/CONCEPT.md:29: "job:" says nothing after its colon or its comma: write "job: say <replacement>", "job: <why>" or "job" alone
claims: none
walls: 4 files and 6 imports read, 1 file in no concept's folder: src/main.rs
failed: 2 errors
```

## A concept proposed for the first time

A folder that holds a `CONCEPT.proposed.md` and no `CONCEPT.md` is a concept's too. Its entry is
checked as proposed, and so are its claims, `CONCEPT.proposed.als`. It becomes the entry once the owner
[accepts](acceptance.md) it.
