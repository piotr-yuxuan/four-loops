---
toc: false
---

# Where to begin

four-loops keeps the words of a project clean while coding agents write its code. The meaning of each
word is stated by the owner in plain language, beside the code that it is for, and the sentences that
matter most are also stated in Alloy, where a program can try to break them.

The pages are of four kinds, after [Diátaxis](https://diataxis.fr/): to learn by doing, to do one
thing, to look something up, and to understand why.

If you have never used it, [install it](how-to/install-four-loops.md), then follow one of the two tutorials, the one that is
closer to your own project. To know first why anybody would want it, read [Concepts
first](explanation/concepts-first.md).

## Learn by doing

- [A new project in Python](tutorials/a-new-project-in-python.md): from an empty folder to a program whose ideas are
  written down, and hold.
- [An existing project in Rust](tutorials/an-existing-project-in-rust.md): a small crate in which one idea has two names,
  brought under its concepts.

## Do one thing

- [Install four-loops](how-to/install-four-loops.md)
- [Find a project's concepts](how-to/find-a-projects-concepts.md): a sitting with an agent, from its first
  question to your yes; and [add one to a project that has
  some](how-to/find-a-projects-concepts.md#add-a-concept-to-a-project-that-has-some).
- [Bring existing code under its concepts, one at a time](how-to/bring-existing-code-under-its-concepts.md)
- [In a project cut into layers](how-to/in-a-project-cut-into-layers.md): when your project has rules of its own on where
  code goes.
- [Take the words alone](how-to/take-the-words-alone.md): when the code is not yours to arrange, as at work.
- [Mend an import that crosses a wall](how-to/mend-an-import-that-crosses-a-wall.md)
- [Change what a concept means](how-to/change-what-a-concept-means.md)
- [Answer a question](how-to/answer-a-question.md)
- [Look for ideas that drifted](how-to/look-for-ideas-that-drifted.md), after a migration or when a second kind of thing arrives.
- [State a claim](how-to/state-a-claim.md), and see whether it can break; and [claim what several concepts
  keep](how-to/state-a-claim.md#claim-what-several-concepts-keep), through the code that joins them.
- [Run the check in CI and before each commit](how-to/run-the-check-in-ci.md)
- [Speed up Alloy](how-to/speed-up-alloy.md)
- [Find out whether it helps](how-to/find-out-whether-it-helps.md): read what each part did and what came of it, and mark it.
- [Update what `init` gave a project](how-to/update-what-init-gave.md), after an update of four-loops.

## Look something up

- [Commands](reference/commands.md): every command, the files that it writes, and the exit statuses.
- [The words of these pages](reference/words.md): what each means here, and what to say instead of others.
- [The entry of a concept](reference/entry.md): the format of `CONCEPT.md`, and what is wrong with one.
- [The claims of a concept](reference/claims.md): `CONCEPT.als`, the checks made on it, and what they say; and `TIES.als`,
  the claims across concepts.
- [Acceptance](reference/acceptance.md): what awaits the owner, how they accept or decline it, and what is recorded.
- [Questions](reference/questions.md): a decision put to the owner as a case with two endings, and their answer.
- [The template](reference/template.md): what `four-loops init` gives a project, and what it does to a file that is there.
- [The page of concepts](reference/page.md): what every agent is given before it writes, and from what.
- [The walls between concepts](reference/walls.md): what may import what, and what a crossing says.
- [Advice on names](reference/advice.md): what an agent is told of a word, when it asks and when it adds a name.
- [The hook](reference/hook.md): what an agent of Claude Code is refused, and what a subagent is given.
- [The journal](reference/journal.md): what each part of the tool did, what came of it, and your marks.
- [Settings](reference/settings.md): `four-loops.toml`, and where a project's concepts are found.
- [Environment](reference/environment.md): the variables that four-loops reads, and where it looks for Alloy.

## Understand why

- [Concepts first](explanation/concepts-first.md): what goes wrong when agents write the code and nobody
  has said what its ideas are.
- [How the parts work together](explanation/how-the-parts-work-together.md): the eight concepts of
  four-loops, followed through one edit of the code and one change of meaning.
- [Why only you accept a meaning](explanation/why-only-you-accept.md): what is lost otherwise, why
  waiting is not failing, and what stops an agent.
- [What a claim is worth](explanation/what-a-claim-is-worth.md): what Alloy is asked, what its answers
  mean, and what it cannot see.
- [Running Alloy fast](explanation/running-alloy-fast.md): where the time went, and what was done.

## Records

They are dated. A correction says that it is one.

- [What each part is worth](explanation/what-each-part-is-worth.md), 24 December 2026: what is known of each part of four-loops, from all the pages
  below. What it brings, what it costs, how often it is right, and what nobody knows yet.
- [What the claims leave untested](explanation/what-the-claims-leave-untested.md), 24 December 2026: how often a claim that holds asks what its
  sentence says, what came of making the claims ask more, and what two careful readers find that no claim did, and the other way round.
- [What the first exercise showed](explanation/first-exercise.md), 20 December 2026.
- [How good it is](explanation/how-good-it-is.md), 22 December 2026: what the tests would notice, how long the hook
  and the check take, and how much memory.
- [What reaches agents](explanation/what-reaches-agents.md), 22 December 2026: whether an entry had come when an agent first
  looked into its folder, and how often what four-loops says of a name is right.
- [What an agent does with a hint](explanation/what-an-agent-does-with-a-hint.md), 22 December 2026: real agents told that a type like
  theirs stood already, or that a word was taken, rightly and wrongly.
- [Does code laid out by concept help?](explanation/laid-out-by-concept.md), 23 December 2026: what a folder for each concept brings together in a real
  program, by a count, and the same requests given to agents in both layouts.
- [What a second place costs](explanation/what-a-second-place-costs.md), 22 December 2026: the same change asked of a program in which an idea has two
  places, and of one in which it has one.
- [Had it seen the original?](explanation/had-it-seen-the-original.md), 23 December 2026: what stood in an agent's context when it wrote a second type or
  rule for an idea that had one, in the owner's real sessions.
- [What sees a second place](explanation/what-sees-a-second-place.md), 23 December 2026: what a fresh reader finds of what an agent has decided twice, and
  what one sentence does just before the commit.
- [One sentence before the commit](explanation/one-sentence-before-the-commit.md), 23 December 2026: the same sentence at 33 requests that had not
  suggested it, what it costs, and where it joins too much.
- [A line or a pause](explanation/a-line-or-a-pause.md), 23 December 2026: the same sentence as one more line of the page that agents read at
  the start, what it leaves for a pause at the commit, and why long sessions are the first doubt.
- [Once for a branch](explanation/once-for-a-branch.md), 23 December 2026: what a fresh reader finds at the end of whole branches of what
  they decide twice, the words that it was given, and what nobody has tried.
- [At an ordinary branch](explanation/at-an-ordinary-branch.md), 24 December 2026: how many of such a reader's lines are right, and the
  branch's own, at the ordinary branches of three projects, and what the word of its judges is worth.
- [What an author does with a list](explanation/an-author-and-a-list.md), 23 December 2026: what such a reader finds in a single change,
  handed to its author before the commit, what is joined and altered for it, and whether two right things are taken for one.
- [Where a second thing is right](explanation/where-a-second-is-right.md), 24 December 2026: what the rules, the sentence, the line and the list
  do where joining would be wrong, as far as a trial that was stopped early can tell.
- [Deep in long work](explanation/deep-in-long-work.md), 23 December 2026: whether agents still do what their owner said early, after long work on
  other things and several compactions.
- [A question understood at once](explanation/a-question-understood-at-once.md), 24 December 2026: how an agent words the case that it puts to you,
  what was changed after one that nobody could have answered, and whether that helps.
- [Each line, read by a stranger](explanation/each-line-read-by-a-stranger.md), 24 December 2026: which of its messages were not understood at
  once, three that misled nearly everybody, and what they say now.
- [The measurements behind running Alloy fast](explanation/alloy-measurements.md), from 26 November 2026.
- [Does it help?](explanation/does-it-help.md), 23 December 2026: the same tasks given to agents that had four-loops, its
  page of words alone, the rules of that page alone, or nothing.
- [Decisions about the tool](decisions/0001-keep-decisions-about-the-tool-in-madr.md), one page for each
  choice whose reasons will be asked for again:
  [behaviour in a second file of Alloy](decisions/0002-behaviour-in-a-second-alloy-file.md), which is
  proposed and waits for its answer, and [claims across concepts](decisions/0003-claim-across-concepts-beside-the-code.md).
- [The tool at version 0.1](research/the-tool-at-0.1/README.md): its tutorial, its guides, its reference,
  its reasons, and the concepts of a real project in Rust as its example store.

For the ideas behind all this, with their evidence and their critics, there is a longer book,
[Concepts that hold](research/monograph/index.md). It was written from
[the idea's record](research/README.md), the notes and sessions of October to December 2026, kept as
they were. Another, [Making it yours](research/making-it-yours/index.md), takes the owner through the tool as it
stood on 22 December 2026. The shortest, [Where it stands](research/where-it-stands/index.md), was written two days later: what is
known of it, what is not, and four ways forward.
