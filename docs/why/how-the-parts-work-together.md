# How the parts work together

**four-loops is eight concepts, and everything begins from the texts that you accepted.** From them comes what an agent meets as it writes code. Into them leads
what happens when a meaning changes. You speak twice in all of it: once to choose, and once to accept.

```mermaid
flowchart LR
  subgraph meaning["When a meaning changes"]
    direction TB
    claim["<b>Claim</b><br/>finds a case that<br/>breaks a sentence"] --> question["<b>Question</b><br/>puts the case to you,<br/>with two endings"]
    question --> acceptance["<b>Acceptance</b><br/>shows you the new text,<br/>and takes your yes"]
  end
  meaning --> entries["<b>Concept</b><br/>the entries that<br/>you accepted"]
  entries --> page["<b>Page</b><br/>gives an agent your words<br/>before it writes"]
  entries --> advice["<b>Advice</b><br/>says what a word means<br/>as the agent uses it"]
  entries --> wall["<b>Wall</b><br/>finds the import<br/>that strays"]
```

The eighth, **Journal**, keeps a line for each remark, question, broken claim, crossed wall and acceptance, and what came of it, so that you judge from what happened whether
the tool helps.

## The eight, each by its purpose

| Concept | Purpose | What you see of it |
|---|---|---|
| **Concept** | state, in your words, what each idea of a project is for | the *entry*, `CONCEPT.md`, such as `src/photos/run/CONCEPT.md` |
| **Page** | give every agent the project's words before it writes | one line for each concept in `AGENTS.md`, and the whole entry when an agent opens a file of its folder with Claude Code's own tools |
| **Wall** | give each concept one place in the code | an error that names an import from one concept's folder into another's, and where the code belongs |
| **Claim** | find where a definition is at odds with itself | sentences of an entry stated in Alloy, in `CONCEPT.als`, and the case that breaks one |
| **Question** | bring you a decision in the form in which you decide best | one small case with two endings; the recommendation after your answer |
| **Acceptance** | keep the meaning yours | whatever differs from the text that you accepted, shown as awaiting you |
| **Advice** | tell an agent what a word means here, as it uses it in a name | a remark that forbids nothing, and one question at the end of its turn |
| **Journal** | let you know whether the tool helps | `four-loops journal`, which you mark right or wrong |

## What ties them

- **Each can be explained without the others.** *Claim* says: this sentence broke, and here is the case. *Question* takes a case and two endings, from
  anybody.
- **Neither calls the other.** Were *Claim* to write questions, nobody could understand or change the one without the other.
- **What joins them is written between them**: *when a claim breaks, a question is asked, with the case that broke it.* four-loops calls this a
  **synchronization**, after Daniel Jackson. Each is one file of `src/syncs/`, the only folder that may import every concept.

These are the synchronizations of today:

| When | Then | You meet it in |
|---|---|---|
| An entry is new or changed | *Page* writes its line and its folder's file; *Wall* takes its folder into account | `four-loops page`, and a yes to `four-loops accept` |
| | *Acceptance* shows it as awaiting you | `four-loops check` |
| You are about to accept | *Claim* says whether the claims hold | `four-loops accept` |
| A claim breaks | *Question* takes the case that breaks it | `four-loops question ask`, which `check` tells the agent to run |
| You answer | an agent writes the sentence that you chose in a proposal; where the ending states none, it mends the code or the claims; after `neither`, your own words say what follows | Claude's dialog, through the skill `open-questions`, or `four-loops question answer` |
| An agent edits an entry | the edit is refused, and the agent is told to propose | Claude Code, through the project's settings and [the hook](../reference/hook.md) |
| A subagent starts without the project's instructions | *Page* gives it the page | the same hook |
| An agent adds a name that holds a word of a concept | *Advice* tells it what the word means here | the same hook |
| An agent ends its turn, and such a name still stands | *Advice* asks it, once, to mend the name or to say why it stays | the same hook, and `four-loops keep` |
| A word is asked, a remark is made, a claim breaks, a wall is crossed, a question is put, a text is accepted or declined | *Journal* keeps a line of it | `four-loops journal` |

**A synchronization happens when a command runs or the hook is called**, since nothing stays awake to watch your files. That is why
`four-loops check` stands before each commit: it finds whatever is out of step, whoever put it so.

## One edit of the code, followed

You ask an agent: *Show the last import of pictures, with what went wrong.* The program is that of [One idea, one name](one-idea-one-name.md).

```mermaid
sequenceDiagram
  participant Agent
  participant Page
  participant Check as four-loops check
  participant Syncs as src/photos/syncs/
  Page->>Agent: Run says how work ended (session starts)
  Agent->>Agent: imports Run's Outcome into importing/
  Agent->>Check: before the commit
  Check-->>Agent: error: wall: Outcome crosses into importing
  Agent->>Syncs: "when an import ends, its run ends"
  Agent->>Check: again
  Check-->>Agent: passed
```

1. **The agent reads your words first.**
   The page has a line for *Run*, so the agent knows that an ending has a name here, and a place:

   ```markdown
   - **Run** (`src/photos/run/`): carry out a piece of work and say how it ended, so that nobody has to guess whether it was done. Avoid: result (say outcome), job (say run), status (say outcome, once the run has ended). Done only there: deciding how a piece of work ended.
   ```

2. **It crosses a wall.**
   It brings the type to where it is working, `from photos.run.outcome import Outcome`, and the check names the line and three ways out:

   ```console
   error: wall: src/photos/importing/session.py:3: `photos.run.outcome.Outcome` crosses the wall between importing and run. A reaction of one to the other belongs in src/photos/syncs/; a name or a value without meaning, in src/photos/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
   ```

   With that one import, *Importing* could no longer be read, tested or changed without *Run*.

3. **It moves the line to where it belongs.**
   *When an import ends, its run ends* is a sentence of neither concept, so it gets a file of its own:

   ```python
   # src/photos/syncs/import_is_a_run.py: an import is a piece of work, so it is carried out as a run.
   from pathlib import Path

   from photos.importing import session
   from photos.run import runs


   def import_pictures(folder: Path) -> None:
       run = runs.start(f"import {folder}")
       left_out = session.bring_in(folder)  # the files that could not be read, each with the reason
       if left_out:
           runs.finish(run, "failed", reasons=left_out)
       else:
           runs.finish(run, "done")
   ```

You did nothing, and the command prints the outcome of the last run that was an import.

### And if the agent had written `ImportResult` all the same?

- **Nothing would have failed.** A new type that imports nothing from *Run* crosses no wall, and no entry has changed.
- **In Claude Code, the agent is told beside the result of its edit:**

  ```text
  `ImportResult` (src/photos/importing/session.py): *Run* avoids *result* and says *outcome*: carry out a piece of work and say how it ended, so that nobody has to guess whether it was done (src/photos/run/). Keep the name only if it means something else here.
  ```

- **It judges, since a program sees the word and not what was meant.** If the name still stands at the end of its turn, it is asked once to mend it or to
  say why it stays, as with `four-loops keep ImportResult 'The server calls it so.'`
- **check:** most such remarks are wrong, on the histories that were tried ([What it brings](what-it-brings.md)).

## One change of meaning, followed

You ask: *Let me carry on an import that was interrupted.* The entry of *Run* knows no such thing.

```mermaid
sequenceDiagram
  actor You
  participant Agent
  participant Check as four-loops check
  Agent->>Agent: writes CONCEPT.proposed.md: resume (run)
  Agent->>Check: tries its claims
  Check-->>Agent: "A run ends once" breaks, and here is the case
  Agent->>You: a question: Monday's import, two endings
  You->>Agent: 2, I want to see that it stopped at noon
  Agent->>Agent: writes your sentence in the proposal
  Agent->>You: four-loops accept
  You->>Check: yes
```

1. **The agent proposes, and may not edit.**
   Beside the entry it writes the whole text again with one action more, *resume (run): a run that was interrupted goes on, and ends later*, and states it in
   Alloy too. Every other agent goes on with the text that you accepted.

2. **A sentence breaks.**
   The entry already says *A run ends once*, and the solver finds a run that had ended and has no ending any more:

   ```console
   ...
   error: claim: src/photos/run/CONCEPT.proposed.als:32: EndsOnce breaks: "A run ends once."
     pre = State$0, post = State$1, r = Run$1
     State$0: started Run$0, Run$1; outcome Run$0 -> Failed$0, Run$1 -> Interrupted$0
     State$1: started Run$0, Run$1; outcome Run$0 -> Failed$0
     ...
     four-loops question ask <id> --claim run.EndsOnce
   ```

   The agent could easily have made the error go, by taking the sentence out. What a run *is* has become undecided, and that is for you.

3. **You get the case, told as something that could happen to you:**

   ```text
   The import of Monday's pictures is interrupted at noon, when the laptop sleeps. At one you ask for it to be
   carried on, and at two it is done. In the evening you look at the list of runs.

   1. The list shows one run, done at two. Nothing says any more that it was interrupted at noon.
      The entry would then say: "A run that was interrupted may be resumed, and then ends again."

   2. The list shows two runs of the same import: one interrupted at noon, one done at two.
      The entry would then say: "An interrupted run is never resumed: its work is started again, as a new run."
   ```

4. **You answer `2`, and only then read what the agent would have recommended.** While a question is open, `check` says that it awaits you, and does not fail.

5. **You accept the text.** `four-loops accept` says that the claims hold, then shows the line that changes:

   ```text
   ---- CONCEPT.md
     ## Operational principle
   + An interrupted run is never resumed: its work is started again, as a new run.
   ...
   > yes
   Accepted: Run.
   ```

6. **The rest follows from your yes.** The proposal takes the place of the entry, the page is written again, and the command ends with the `git` line that
   keeps all of it, for you to run. The code comes last: a few lines in the synchronization that you have seen.

You typed two lines in all, one to choose and one to accept. [Why only you accept a meaning](why-only-you-accept.md) says why neither was left to an
agent, and [What a claim is worth](what-a-claim-is-worth.md) how far you may trust what the solver said.
