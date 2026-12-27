# Bring somebody into a project

At the end of this guide, a person who has never seen the project can say what each of its ideas is for, and where a change belongs, before they have read much code. It is meant to fill a
morning; nobody has measured it. It is for whoever
answers for a project that has [entries](../reference/entry.md), and wants somebody else to work on it, or to take it over. [An agent](#an-agent) needs none of this: it reads the page by itself.

```mermaid
sequenceDiagram
  actor You
  actor Them as The newcomer
  participant Entries
  You->>Entries: put them in order: four-loops check
  Them->>Entries: read each, half an hour
  Them->>You: tell each purpose back, in their own words
  You->>Them: two cases on the edge of each idea
  Them->>You: which idea answers, and what follows
  Them->>Entries: propose what they stumbled on
```

## 1. Put the entries in order

A text that no longer counts would teach them something false:

```console
$ four-loops check
...
passed; nothing awaits the owner
```

If something awaits you, accept or decline it first. An entry can also have stopped being true of the code without anybody noticing: ask yourself of each whether the program still does this, and
[change what it means](change-what-a-concept-means.md) where it does not.

## 2. Let them read, in this order

1. **The page**, in `AGENTS.md`: one line for each idea, which is the whole project in a minute.
2. **Each entry**, `CONCEPT.md`, beginning with those that the others speak of. Eight of them are some 1,400 words.
3. **The synchronizations**, by their file names alone, where the project has walls. In `src/photos/syncs/`, a file named `import_is_a_run.py` says that an import is carried out as a run.

Ask them to write down each word that they had to guess, and to open no other code yet.

## 3. Have them tell it back

For each idea, they say without looking what the program would no longer do for anybody if the idea were gone. Listen for two things:

| What you hear | What it says |
|---|---|
| the purpose, in other words | they have it |
| what the program stores: "a run is a row with a date" | they read *State* and missed *Purpose*: tell them its story, the *Operational principle* |
| something true that no entry says | the entry lacks it: note it for step 5 |

## 4. Put cases to them

Reading feels like understanding, and a case shows the difference. Take two for each idea, one inside it and one just outside, from what the entry says under *What it is not*. For the program that imports pictures:

> The laptop goes to sleep half way through an import. In the evening Ada asks for the last import. What does she read, and which idea answers her?

> A memory stick holds the beach again, under another name. Ada imports it. How many beaches are there, and which idea decides?

<details><summary>What to expect</summary>

- *Run* answers the first: *interrupted*, since it alone decides how a piece of work ended. "*Importing* does" is the common mistake, and the very one that writes a second type.
- *Importing* answers the second: one beach, since a picture is its content and not its name.

</details>

Where an answer is wrong and the entry does say it, read the sentence together. Where two answers are both sound, you have found something that the project never decided: put it as [a question](answer-a-question.md).

## 5. Keep what they stumbled on

A newcomer sees what you no longer can, and only for a day or two. Have them write each stumble as a proposal, beside the entry, as `CONCEPT.proposed.md`. You then accept it, or not:

```console
$ four-loops accept
```

The skill `/cold-reader` asks the same of strangers who are agents, at any time.

## 6. Give them a first change

Choose one that touches two ideas, and ask before they open an editor: which folder is each part for, and what is written between them? They check themselves with two commands:

```console
$ four-loops ask result
$ four-loops check
```

The first says what a word means here, and which names hold it. The second says whether an import crossed from one idea into another.

## Hand the project over

- **Whoever answers for the words changes, and no file says who that is by itself.** The record of an acceptance holds a day and your words; the commit that brought it holds the name. Say who it is now, in `AGENTS.md` or, with
  [the words alone](take-the-words-alone.md), in the `README.md` beside the entries.
- **Have the new owner go through steps 2 to 4, then change one sentence themselves**, however small, and accept it. Whoever has never typed `yes` will take the texts for yours.
- **Leave the open questions open.** They are the decisions that you did not take: `four-loops question show` lists them, without the recommendation.

## An agent

- **It reads the page when its session starts**, where it reads `AGENTS.md`, or a `CLAUDE.md` that imports it.
- **In Claude Code it is given the whole entry** when it opens a file of an idea's folder with the editor's own tools, and not through the shell; its subagents `Explore` and `Plan`, which do not read the project's instructions, are given the page by [the hook](../reference/hook.md). With the
  words alone it has neither.
- **Another kind of agent** can be told in one line: *read `AGENTS.md`, and run `four-loops ask <word>` before you name something.*
