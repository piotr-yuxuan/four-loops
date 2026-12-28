# An existing project in Rust

At the end of this lesson you can find, in a program that exists already, an idea that goes by two names. You can say in a
few lines what it means, let a solver look for a gap in what you said, and move the code to where the idea now lives.
You learn it on a small program that works, and has begun to contradict itself.

four-loops keeps one short text for each idea of a program, which coding agents read before they write. There are [three
ways](../../README.md#choose-your-way) to use it, each of which holds the one before:

- **Words**: the texts alone. [Your first word](your-first-word.md) teaches this way, and is the shorter lesson.
- **Words and walls**: each idea has its folder too, and the check finds every import that leads from one into another.
  [A new project in Python](a-new-project-in-python.md) teaches it.
- **Words, walls and claims**: a solver also tries to break some sentences of the texts. **This lesson teaches this
  way.**

It takes about forty minutes. You need Rust, git and `four-loops`, with its Java and its Alloy ([install
four-loops](../how-to/install-four-loops.md)). You need to know a little Rust, and nothing of Alloy.

This is the way through it:

```mermaid
flowchart LR
  see["See a program<br/>contradict itself"] --> say["Say what its<br/>two ideas are"]
  say --> solve["Let a solver find<br/>a forgotten case"]
  solve --> decide["Decide it,<br/>and accept<br/>the texts"]
  decide --> move["Move the code<br/>under the texts"]
```

Type each command that follows a `$`. What it prints is shown below it, where `...` stands for something that is left
out, or that differs on your machine. Where a file is shown, save it whole, under the path that stands above it. Seven
questions stand on the way: answer each of them for yourself before you open its answer, since the next step rests on it.

## The program

It is called `photos`, and copies the pictures of a folder into a collection. Begin in an empty folder of that name:

```console
$ mkdir photos
$ cd photos
```

A crate needs its manifest:

`Cargo.toml`:

```toml
[package]
name = "photos"
version = "0.1.0"
edition = "2024"
```

The code is three files. The first one knows what a piece of work is, and how it ended:

`src/run.rs`:

```rust
//! A piece of work, and how it ended.

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Done,
    Failed(Vec<String>),
}

pub struct Run {
    pub work: String,
    pub outcome: Option<Outcome>,
}

impl Run {
    pub fn start(work: String) -> Run {
        let outcome = None;
        Run { work, outcome }
    }

    pub fn finish(&mut self, outcome: Outcome) {
        self.outcome = Some(outcome);
    }
}

#[test]
fn a_run_says_how_it_ended() {
    let mut run = Run::start("import holidays".to_string());
    assert_eq!(run.outcome, None);
    run.finish(Outcome::Done);
    assert_eq!(run.outcome, Some(Outcome::Done));
}
```

The second one brings the pictures in. A file that is empty, as a camera leaves one when its battery dies, is left
out:

`src/importing.rs`:

```rust
//! Brings the pictures of a folder into the collection.

use std::{fs, path::Path};

use crate::run::{Outcome, Run};

/// What came of an import.
pub struct ImportResult {
    pub success: bool,
    pub errors: Vec<String>,
}

/// Copies the pictures of a folder into `collection/`.
pub fn bring_in(folder: &Path) -> (Run, ImportResult) {
    let mut run = Run::start(format!("import {}", folder.display()));
    let mut errors = Vec::new();
    fs::create_dir_all("collection").expect("a folder for the collection");
    for file in fs::read_dir(folder).expect("a folder of pictures") {
        let file = file.expect("a file of the folder");
        let name = file.file_name().display().to_string();
        let picture = fs::read(file.path()).expect("a file that can be read");
        if picture.is_empty() {
            errors.push(format!("{name}: empty"));
            run.finish(Outcome::Failed(errors.clone()));
        } else {
            fs::write(Path::new("collection").join(name), picture).expect("room for a picture");
        }
    }
    run.finish(Outcome::Done);
    let success = errors.is_empty();
    (run, ImportResult { success, errors })
}

/// The line that says how the import of a folder ended.
pub fn line(folder: &str, run: &Run) -> String {
    let ending = match &run.outcome {
        Some(Outcome::Done) => "done".to_string(),
        Some(Outcome::Failed(reasons)) => format!("failed, {}", reasons.join(", ")),
        None => "not ended".to_string(),
    };
    format!("The import of {folder}: {ending}")
}
```

The third one is the command line:

`src/main.rs`:

```rust
mod importing;
mod run;

use std::path::Path;

fn main() {
    let folder = std::env::args().nth(1).expect("usage: photos <folder>");
    let (run, result) = importing::bring_in(Path::new(&folder));
    println!("{}", importing::line(&folder, &run));
    if !result.success {
        println!("Errors of {}: {}", run.work, result.errors.join(", "));
    }
}
```

What the program makes and what you feed it stay out of git:

`.gitignore`:

```text
/target/
/collection/
/holidays/
```

Now a folder to import. The program never looks inside a picture, so a line of text will do for the harbour. The
beach is empty:

```console
$ mkdir holidays
$ echo "The harbour at noon" > holidays/harbour.jpg
$ touch holidays/beach.jpg
$ cargo run --quiet -- holidays
The import of holidays: done
Errors of import holidays: beach.jpg: empty
```

Read the two lines again. The import is done, and it had an error.

**Question 1.** The program compiles, and its test passes. The first line comes from the type `Outcome`, the second from
the type `ImportResult`. Which of the two types is wrong?

<details><summary>Answer</summary>

Neither, taken alone: each of them can say that an import failed, and why. The fault is that there are two. Each is filled
in by a line of its own, nothing holds the two lines together, and so one came to say *done* and the other *error*. If you
mend the line that is mistaken, the two can part again at the next change.

</details>

Put the program in git as it is, since this is where you start from:

```console
$ git init --quiet
$ git add .
$ git commit --quiet -m "Import the pictures of a folder"
```

## Give it what four-loops needs

```console
$ four-loops init rust
created: .claude/agents/careful-reader.md
created: .claude/agents/cold-reader.md
created: .claude/agents/question-reader.md
created: .claude/settings.json
...
created: AGENTS.md
created: CLAUDE.md
...
created: four-loops.toml
...
```

`init` saw that the crate has code, so it only added files beside it: your three sources, your `Cargo.toml` and your
`.gitignore` are as you left them. Four of the new files matter today:

- `four-loops.toml` says that your concepts are to live below `src/`;
- `AGENTS.md` holds the page of concepts, which every agent reads when it starts. It names none yet;
- `CLAUDE.md` leads Claude Code to that page;
- `.claude/settings.json` lets an agent run the check, and refuses it the acts that are yours alone.

```console
$ git add .
$ git commit --quiet -m "Give the project four-loops"
$ four-loops check
claims: none
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/importing.rs, src/main.rs, src/run.rs
passed; nothing awaits the owner
```

The first line counts the *claims*, the sentences that a solver has tried to break. You will write one below. The second
speaks of the *walls*, which will stand between the ideas of the program and stop an import from one into another.

**Question 2.** The program still contradicts itself. Why does the check pass?

<details><summary>Answer</summary>

It holds the code to what you have said, and you have said nothing yet. No idea has a folder, so there is no wall, and no
sentence is stated, so there is nothing to break. four-loops does not look for contradictions in the code: to find the
ideas is for somebody who reads it, and that is the next step.

</details>

## Find the ideas

Read the three files once more, and ask of each what it does for you, not what it stores.

`importing.rs` brings pictures into the collection. That is one idea. Call it *Importing*.

`run.rs` carries out a piece of work and says how it ended. That is a second one, *Run*. How the work ended is an
`Outcome`.

Now look for the same question elsewhere: *how did this piece of work end?* `importing.rs` answers it too, in a type
of its own, `ImportResult`, with a `success` and some `errors`. So there are three types that matter here, but only
two ideas. `Outcome` and `ImportResult` are **one idea under two names**:

```mermaid
flowchart LR
  question["How did<br/>the import end?"]
  question --> outcome["<b>Outcome</b><br/>in run.rs"]
  question --> result["<b>ImportResult</b><br/>in importing.rs"]
  outcome --> done["<i>done</i>"]
  result --> error["<i>beach.jpg: empty</i>"]
```

In a project of real size, you would do this with an agent: the skill `/concept-design`, which `init` has just
added, reads the code and asks you one small case at a time ([find a project's
concepts](../how-to/find-a-projects-concepts.md)).

## Say what they mean

Each idea now gets its *entry*, a file `CONCEPT.md` in a folder of its own. You are the owner of this project, so
you write it, in your own words. Here is the one for *Run*:

`src/run/CONCEPT.md`:

```markdown
# Run

## Purpose

Carry out a piece of work and say how it ended, so that nobody has to guess whether it was done.

## Operational principle

After a piece of work is started as a run, and the run ends, whoever asks later is told how it ended: done, or
failed with its reasons. A run ends once.

## State

- For each run: its work and, once it has ended, its outcome.

## Actions

- start (work): a run of this work begins.
- finish (run, reasons): the run ends. Its outcome is failed, with these reasons or, when there are none, done.

## Words to use

- run
- outcome: how a run ended

## Words to avoid

- result: say outcome

## What it is not

A record of what the work printed.

## Done here and nowhere else

Deciding how a piece of work ended.
```

The *operational principle* is a short story in which the idea does its work. Two other lines speak of what you have
just found: a *result* is to be called an outcome, and nobody but *Run* decides how a piece of work ended.

The entry of *Importing* says the same thing from its own side, under *What it is not*:

`src/importing/CONCEPT.md`:

```markdown
# Importing

## Purpose

Bring the pictures of a folder into the collection, so that they are all in one place.

## Operational principle

After somebody names a folder, the collection holds a copy of each of its pictures. A file that is empty is left
out, and named with the reason.

## State

- The collection: the pictures that were brought in.

## Actions

- bring in (folder): the collection gets a copy of each picture of this folder, and each file that is left out is
  named.

## What it is not

A judgement of how the import ended: it says which files were left out, and no more.

## Done here and nowhere else

Deciding which files of a folder are brought in.
```

```console
$ four-loops check
awaiting the owner: acceptance: Importing was never accepted
awaiting the owner: acceptance: Run was never accepted
...
note: wall: src/importing.rs: the code of importing is not in its folder yet: 2 of its imports will cross a wall once it is src/importing/mod.rs
note: wall: src/run.rs: the code of run is not in its folder yet: 0 of its imports will cross a wall once it is src/run/mod.rs
claims: none
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/importing.rs, src/main.rs, src/run.rs
passed; 2 await the owner: `cd '.../photos' && four-loops accept`
```

The check reads both entries, and finds nothing wrong with their form. They *await the owner*: they count for
nothing until you accept them, and you are not going to do so yet. The two notes are about the code, which still lies
beside the new folders. It can wait.

## Try to break a sentence

The entry says: *A run ends once.* It sounds true. Is it, if everybody does what the entry says and no more? That
question can be put to a solver, Alloy. You state the actions, then the sentence, and Alloy looks for a case in which
the actions are followed and the sentence is false. A sentence stated so is called a **claim**.

An agent usually writes this file. Today, put it beside the entry yourself, then read it from top to bottom:

`src/run/CONCEPT.als`:

```alloy
-- One sentence of CONCEPT.md, stated so that Alloy can try to break it.

sig Run {}
abstract sig Outcome {}
one sig Done, Failed extends Outcome {}

-- What is known at one moment: which runs were started, and the outcome of those that have ended.
sig State { started: set Run, outcome: Run -> lone Outcome }

-- The two actions, each between the moment before it, `pre`, and the moment after it, `post`.
pred start[pre, post: State, r: Run] {
  r not in pre.started
  post.started = pre.started + r
  post.outcome = pre.outcome
}
pred finish[pre, post: State, r: Run, o: Outcome] {
  r in pre.started
  post.started = pre.started
  post.outcome = pre.outcome ++ r -> o
}
-- Either of them.
pred step[pre, post: State] {
  some r: Run | start[pre, post, r] or (some o: Outcome | finish[pre, post, r, o])
}

-- "A run ends once."
assert EndsOnce {
  all pre, post: State, r: Run |
    step[pre, post] and some pre.outcome[r] implies post.outcome[r] = pre.outcome[r]
}
check EndsOnce for 2
```

- Each `sig` is a kind of thing: runs, outcomes, of which there are two, and moments, called `State`. At a moment,
  each run has at most one outcome, which is what `lone` says.
- Each `pred` is an action of the entry, told by what is true before it and after it. To *finish* a run, it must have
  been started. Afterwards the same runs are started, and `++` puts this outcome in the place of the one that the run
  had, if it had one.
- The `assert` is the sentence: whatever the step, a run that had an outcome before it has the same one after it.
- The last line asks for a case that breaks it, among all those with at most two of each kind of thing.

**Question 3.** Will Alloy find a case? Look at the first line of `finish`, which says when a run can be finished, and at
its last line, which says what is then different.

<details><summary>Answer</summary>

It will. To be finished, a run must have been started, and nothing more is asked of it. A run that has ended was started
too, so it can be finished a second time, and `++` then puts the new outcome in the place of the old one.

</details>

```console
$ four-loops check
...
error: claim: src/run/CONCEPT.als:27: EndsOnce breaks: "A run ends once."
  pre = State$0, post = State$1, r = Run$0
  State$0: started Run$0; outcome Run$0 -> Failed$0
  State$1: started Run$0; outcome Run$0 -> Done$0
  Run$0, Done$0, Failed$0
  four-loops question ask <id> --claim run.EndsOnce
claims: 8 of 9 checks passed in ...
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/importing.rs, src/main.rs, src/run.rs
failed: 1 error; 2 await the owner: `cd '.../photos' && four-loops accept`
```

The sentence breaks. Read the case as a story. `Run$0` is some run, and `State$0` and `State$1` are two moments that
follow each other:

```mermaid
flowchart LR
  subgraph before["State$0, the moment before"]
    failed["Run$0<br/>its outcome: <b>failed</b>"]
  end
  subgraph after["State$1, the moment after"]
    done["Run$0<br/>its outcome: <b>done</b>"]
  end
  failed -->|"finish,<br/>a second time"| done
```

Nothing in the entry forbids a second ending: the action says that *the run ends*, and not what happens to a run that has
ended already. (The other eight checks are some that four-loops [makes by itself](../reference/claims.md#the-checks).)

**Question 4.** Alloy has never read your code: it found this gap in your words. Where in `importing.rs` does the very
same story happen?

<details><summary>Answer</summary>

In `bring_in`. At the empty beach it finishes the run as failed, goes on with the other files and, after the last one,
finishes the same run as done. That second `finish` is why the program said *done*. The mistake came into the code
through the hole in the definition.

</details>

## Put it to the owner

What should happen to the second ending? Neither Alloy nor an agent can tell, because both ways make sense. It is a
decision about meaning, so it goes to the owner as a *question*: one small case, with two endings to choose from.

An agent would write it. Do so in its place, then you will change chairs:

`question.toml`:

```toml
case = """
The import of holidays finds beach.jpg empty, so its run ends: failed, with beach.jpg as the reason. The import
goes on with the other pictures and, after the last one, says that the run is done. You ask how the import of
holidays ended."""

[[ending]]
happens = "It failed, because of beach.jpg. What was said after that is refused."
says = "A run ends once, and what it says after is refused."

[[ending]]
happens = "It is done. The last word counts."
says = "A run may end again, and its last outcome counts."

[recommendation]
ending = 1
because = "Whoever reads that the run is done never learns that a picture is missing."
```

Ask it under a name of a few words, with the command that the error gave:

```console
$ four-loops question ask holidays-ended --claim run.EndsOnce < question.toml
asked, in .four-loops/questions/holidays-ended.toml
The owner answers with `cd '.../photos' && four-loops question answer holidays-ended`
$ rm question.toml
```

The question is kept in the project from now on, so the file that you wrote has served.

Now you are the owner again. The next command stops and waits for you. Read the case, type `1` and a few words on why,
then, when it asks once more, press Enter to keep your answer:

```console
$ four-loops question answer holidays-ended
About Run, from claim EndsOnce, asked on ....

The import of holidays finds beach.jpg empty, so its run ends: failed, with beach.jpg as the reason. The import
goes on with the other pictures and, after the last one, says that the run is done. You ask how the import of
holidays ended.

1. It failed, because of beach.jpg. What was said after that is refused.
   The entry would then say: "A run ends once, and what it says after is refused."

2. It is done. The last word counts.
   The entry would then say: "A run may end again, and its last outcome counts."

Answer `1`, `2` or `neither`, with words after it if you like, or `not yet`. Anything else changes nothing.
> 1, a missing picture must show

Your answer is kept. The recommendation was 1: Whoever reads that the run is done never learns that a picture is missing.

Enter keeps your answer; another one replaces it, and `not yet` opens the question again.
...
What follows: an agent writes this sentence in the proposal of the entry, `CONCEPT.proposed.md`, and the claim that states it in `CONCEPT.proposed.als`, for the owner to accept:

  A run ends once, and what it says after is refused.

`four-loops check` keeps a note until an entry holds it.
```

The recommendation was shown only after you had chosen, so that the choice was yours. You have now decided, and
given your reason for, a case that the code had settled by accident.

**Question 5.** If you ran `four-loops check` at this moment, would the claim hold?

<details><summary>Answer</summary>

No, it would break as before. Your answer says which sentence is to be written, and changes no text. The entry still holds
the old sentence, and its action *finish* still takes a run that has ended.

</details>

## Follow the answer

From a claim that breaks to a meaning that everybody works from, you speak twice: once to choose, and once to accept.

```mermaid
flowchart LR
  breaks["A claim<br/>breaks"] -->|"an agent<br/>asks"| question["A question:<br/>one case,<br/>two endings"]
  question -->|"<b>you<br/>choose</b>"| text["New text for<br/>the entry and<br/>its claims"]
  text -->|"<b>you<br/>accept</b>"| meaning["The meaning<br/>that every<br/>agent reads"]
```

The new text comes next. An agent would now propose it beside the entry, in a file `CONCEPT.proposed.md`, since it may not
touch the entry itself. You may, and you have not accepted this one yet, so change it directly. Two sentences differ: the
last one of the operational principle, which is now the one that you chose, and the action *finish*, which speaks of
*a run that has not ended*.

`src/run/CONCEPT.md`:

```markdown
# Run

## Purpose

Carry out a piece of work and say how it ended, so that nobody has to guess whether it was done.

## Operational principle

After a piece of work is started as a run, and the run ends, whoever asks later is told how it ended: done, or
failed with its reasons. A run ends once, and what it says after is refused.

## State

- For each run: its work and, once it has ended, its outcome.

## Actions

- start (work): a run of this work begins.
- finish (run, reasons): a run that has not ended ends. Its outcome is failed, with these reasons or, when there
  are none, done.

## Words to use

- run
- outcome: how a run ended

## Words to avoid

- result: say outcome

## What it is not

A record of what the work printed.

## Done here and nowhere else

Deciding how a piece of work ended.
```

The claims follow. The first line of *finish* gains `and no pre.outcome[r]`, which says that this run has no outcome
yet, and the comment above the assertion quotes the new sentence:

`src/run/CONCEPT.als`:

```alloy
-- One sentence of CONCEPT.md, stated so that Alloy can try to break it.

sig Run {}
abstract sig Outcome {}
one sig Done, Failed extends Outcome {}

-- What is known at one moment: which runs were started, and the outcome of those that have ended.
sig State { started: set Run, outcome: Run -> lone Outcome }

-- The two actions, each between the moment before it, `pre`, and the moment after it, `post`.
pred start[pre, post: State, r: Run] {
  r not in pre.started
  post.started = pre.started + r
  post.outcome = pre.outcome
}
pred finish[pre, post: State, r: Run, o: Outcome] {
  r in pre.started and no pre.outcome[r]
  post.started = pre.started
  post.outcome = pre.outcome ++ r -> o
}
-- Either of them.
pred step[pre, post: State] {
  some r: Run | start[pre, post, r] or (some o: Outcome | finish[pre, post, r, o])
}

-- "A run ends once, and what it says after is refused."
assert EndsOnce {
  all pre, post: State, r: Run |
    step[pre, post] and some pre.outcome[r] implies post.outcome[r] = pre.outcome[r]
}
check EndsOnce for 2
```

```console
$ four-loops check
...
claims: 9 of 9 checks passed in ...
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/importing.rs, src/main.rs, src/run.rs
passed; 2 await the owner: `cd '.../photos' && four-loops accept`
```

The definition now says what happens in the case that was missing. Alloy looks for a way round it, and finds none among
the cases that it tries.

**Question 6.** Nine of nine checks passed. Does the *program* now end a run only once?

<details><summary>Answer</summary>

No. You changed two texts and no code: `importing.rs` still finishes its run twice. A claim that holds says that your
sentences agree with each other, in small cases, and nothing of the program ([what a claim is
worth](../why/what-a-claim-is-worth.md)). To bring the code under the words is the second half of this lesson.

</details>

## Accept the two entries

Everything so far was a draft. Now make it the meaning of this project. The command shows each concept whole, one
after the other, and waits for your `yes`. Only you can give it: the command refuses to run without a terminal, and
the settings that `init` wrote refuse it to agents ([why only you accept a meaning](../why/why-only-you-accept.md)).

```console
$ four-loops accept

Importing, in src/importing/ (1 of 2)

It has no claims.
You have not accepted it yet.
This is its whole text.
...
`yes` accepts it, with words after it if you like. Anything else changes nothing. Ctrl-D stops here, and keeps what you accepted.
> yes
Accepted: Importing.

Run, in src/run/ (2 of 2)

As it stands, its claims hold: no case was found against them. They quote 1 of its sentences.
You have not accepted it yet.
This is its whole text.
...
`yes` accepts it, with words after it if you like. Anything else changes nothing.
> yes, a run ends once
Accepted: Run.

This line keeps it in git, without which no other worktree has it:

git -C '.../photos' add -- '.four-loops/accepted/importing.toml' ...
```

The line at the end commits what you have just accepted, and nothing else that you might be working on. Here there is
nothing else, so the usual commands do the same:

```console
$ git add .
$ git commit --quiet -m "Accept Importing and Run"
```

Accepting also wrote what is made from the entries. Look at the page that every agent now reads:

```console
$ grep '^- \*\*' AGENTS.md
- **Importing** (`src/importing/`): bring the pictures of a folder into the collection, so that they are all in one place. Done only there: deciding which files of a folder are brought in.
- **Run** (`src/run/`): carry out a piece of work and say how it ended, so that nobody has to guess whether it was done. Avoid: result (say outcome). Done only there: deciding how a piece of work ended.
```

An agent that is asked to show the last import is now told, before it begins, that a run says how a piece of work
ended, and that nothing else does.

## Move the code of Run

The words are settled. The code comes next, one concept at a time. The notes of the check told you where to begin:
none of the imports of `run.rs` will cross a wall, and two of `importing.rs` will. So *Run* goes first. In Rust,
`src/run.rs` and `src/run/mod.rs` are the same module, and nothing else has to change:

```console
$ git mv src/run.rs src/run/mod.rs
$ cargo run --quiet -- holidays
The import of holidays: done
Errors of import holidays: beach.jpg: empty
$ four-loops check
note: wall: src/importing.rs: the code of importing is not in its folder yet: 2 of its imports will cross a wall once it is src/importing/mod.rs
claims: 9 of 9 checks passed
walls: 3 files and 2 imports read, 2 files in no concept's folder: src/importing.rs, src/main.rs
passed; nothing awaits the owner
$ git add .
$ git commit --quiet -m "Move the code of Run into its folder"
```

The program works as before, contradiction included, with one of its two ideas in its place.

## Move the code of Importing

```console
$ git mv src/importing.rs src/importing/mod.rs
$ four-loops check
error: wall: src/importing/mod.rs:5: 2 imports cross the wall between importing and run: `crate::run::Outcome`, `crate::run::Run`. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
claims: 9 of 9 checks passed
walls: 3 files and 2 imports read, 1 file in no concept's folder: src/main.rs
failed: 1 error
```

These are the two imports that the note had promised. No concept's folder may import another's: that is the *wall*.
It has just stopped the very line by which *Importing* decided how a run ended, although the entry of *Run* says
that this is done there and nowhere else.

**Question 7.** The quickest way to silence this error is to give `importing/` a type of its own that says how an import
ended, and to import nothing. What would the check say then, and what would you have?

<details><summary>Answer</summary>

It would pass, since no import would cross a wall. And you would have `ImportResult` once more: one idea under two names,
which is where you began. That is why the message ends with *Do not copy the type*. A wall sees imports alone: against a
second type, you have the words that agents read.

</details>

So *Importing* keeps what it alone knows, which files were left out and why. It returns that, and speaks of runs no
more. `ImportResult` is gone:

`src/importing/mod.rs`:

```rust
//! Brings the pictures of a folder into the collection.

use std::{fs, path::Path};

/// Copies the pictures of a folder into `collection/`, and says which files were left out, each with the reason.
pub fn bring_in(folder: &Path) -> Vec<String> {
    let mut left_out = Vec::new();
    fs::create_dir_all("collection").expect("a folder for the collection");
    for file in fs::read_dir(folder).expect("a folder of pictures") {
        let file = file.expect("a file of the folder");
        let name = file.file_name().display().to_string();
        let picture = fs::read(file.path()).expect("a file that can be read");
        if picture.is_empty() {
            left_out.push(format!("{name}: empty"));
        } else {
            fs::write(Path::new("collection").join(name), picture).expect("room for a picture");
        }
    }
    left_out
}

/// The line that says how the import of a folder ended.
pub fn line(folder: &str, ending: &str) -> String {
    format!("The import of {folder}: {ending}")
}
```

*Run* does what its entry says. `finish` takes the reasons and decides the outcome, and it refuses a run that has
ended. *Run* also says how its outcomes are written. The new test is your answer to the question:

`src/run/mod.rs`:

```rust
//! A piece of work, and how it ended.

use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Outcome {
    Done,
    Failed(Vec<String>),
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Outcome::Done => write!(f, "done"),
            Outcome::Failed(reasons) => write!(f, "failed, {}", reasons.join(", ")),
        }
    }
}

pub struct Run {
    pub work: String,
    pub outcome: Option<Outcome>,
}

impl Run {
    pub fn start(work: String) -> Run {
        let outcome = None;
        Run { work, outcome }
    }

    /// Ends the run: failed with these reasons or, when there are none, done.
    pub fn finish(&mut self, reasons: Vec<String>) {
        assert!(self.outcome.is_none(), "a run ends once: {}", self.work);
        self.outcome = Some(match reasons.is_empty() {
            true => Outcome::Done,
            false => Outcome::Failed(reasons),
        });
    }
}

#[test]
fn a_run_says_how_it_ended() {
    let mut run = Run::start("import holidays".to_string());
    assert_eq!(run.outcome, None);
    run.finish(vec!["beach.jpg: empty".to_string()]);
    assert_eq!(run.outcome.unwrap().to_string(), "failed, beach.jpg: empty");
}

#[test]
#[should_panic(expected = "a run ends once")]
fn what_a_run_says_after_its_end_is_refused() {
    let mut run = Run::start("import holidays".to_string());
    run.finish(vec!["beach.jpg: empty".to_string()]);
    run.finish(vec![]);
}
```

Neither knows the other now. What joins them is a sentence that belongs to neither: *an import is a piece of work, so
it is carried out as a run*. Such a reaction of one concept to another is a *synchronization*. It has a file of its own
in `src/syncs/`, the one folder that may import every concept:

`src/syncs/import_is_a_run.rs`:

```rust
//! An import is a piece of work, so it is carried out as a run.

use std::path::Path;

use crate::importing;
use crate::run::Run;

pub fn import_pictures(folder: &Path) -> Run {
    let mut run = Run::start(format!("import {}", folder.display()));
    run.finish(importing::bring_in(folder));
    run
}
```

A second one hands the outcome over to the line that is shown:

`src/syncs/last_import.rs`:

```rust
//! The last import is shown with the way in which its run ended.

use crate::importing;
use crate::run::Run;

pub fn last_import(folder: &str, run: &Run) -> String {
    let ending = run
        .outcome
        .as_ref()
        .map_or("not ended".to_string(), |outcome| outcome.to_string());
    importing::line(folder, &ending)
}
```

`src/syncs/mod.rs`:

```rust
//! What happens in one concept because of another, one file for each such reaction.

pub mod import_is_a_run;
pub mod last_import;
```

The command line calls the two, and has nothing left to add:

`src/main.rs`:

```rust
mod importing;
mod run;
mod syncs;

use std::path::Path;

use syncs::import_is_a_run::import_pictures;
use syncs::last_import::last_import;

fn main() {
    let folder = std::env::args().nth(1).expect("usage: photos <folder>");
    let run = import_pictures(Path::new(&folder));
    println!("{}", last_import(&folder, &run));
}
```

Import the same folder again:

```console
$ cargo run --quiet -- holidays
The import of holidays: failed, beach.jpg: empty
$ cargo test --quiet
...
test result: ok. 2 passed; 0 failed; ...
...
$ four-loops check
claims: 9 of 9 checks passed
walls: 6 files and 4 imports read, 1 file in no concept's folder: src/main.rs
passed; nothing awaits the owner
```

One line, and it is true. The file in no concept's folder is `main.rs`, which belongs to none. This is where
everything now lies:

```mermaid
flowchart TB
  main["src/main.rs"] --> syncs
  syncs["<b>src/syncs/</b><br/>import_is_a_run.rs<br/>last_import.rs"]
  importing["<b>src/importing/</b><br/>which files are<br/>left out, and why"]
  wall[["the wall:<br/>no import,<br/>either way"]]
  run["<b>src/run/</b><br/>how a piece<br/>of work ended"]
  syncs --> importing
  syncs ~~~ wall
  syncs --> run
```

Each arrow is an import. The next change to how work ends is made in `src/run/`, and there is no second place to forget.

```console
$ git add .
$ git commit --quiet -m "Let the run alone say how an import ended"
$ git log --format=%s
Let the run alone say how an import ended
Move the code of Run into its folder
Accept Importing and Run
Give the project four-loops
Import the pictures of a folder
```

## What you can do now

- Find one idea under two names, by asking of each type which question it answers.
- Say what an idea means in an entry, and state one of its sentences so that a solver can try to break it.
- Read the case that breaks a sentence as a story of two moments, and decide what should happen.
- Say what a claim that holds is worth: it speaks of your words, and not of your code.
- Bring code under its words one idea at a time, in a program that goes on working at each step.

## Where to go from here

- In your own project, start with a sitting: [find a project's concepts](../how-to/find-a-projects-concepts.md).
- Then [bring its code under them](../how-to/bring-existing-code-under-its-concepts.md), one at a time, over as many
  days as you like.
- When a wall stops an import, [mend it](../how-to/mend-an-import-that-crosses-a-wall.md).
- When a sentence deserves a claim, [state it](../how-to/state-a-claim.md).
- Why all this comes before the code: [One idea, one name](../why/one-idea-one-name.md).
