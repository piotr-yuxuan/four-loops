# Take only a part, and keep your folders

You need not move a file to use four-loops, nor take all of it. Begin with one word, add a part when you miss it, and stop where it serves you. At the end of this
guide you know which part to take first, where its files go in *your* tree, and how to put a part down again.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/your-folders-dark.svg">
  <img alt="The same project three times. In the first, the words lie in docs/words and the code has not moved. In the second, the ideas have their folders inside a layer that the project had already. In the third, each idea has its folder, with its text and its code." src="../diagrams/your-folders-light.svg">
</picture>

## Choose the part that you miss

None of these parts needs another but the words, and none asks you to move code that it does not concern.

| You notice that | Take | It asks of you | Nothing else changes |
|---|---|---|---|
| agents call one idea by several names | **the words**: one short text for each idea | ten minutes for the first word | no code moves; any language; no Java, no hook |
| the rules of one idea contradict each other | **claims** for that idea alone | a few lines of Alloy, which an agent writes, each beside the sentence that it tries to break; Java | the other ideas need none, and no wall is needed |
| two ideas lean on each other's insides | **walls**, in Rust, Python or Clojure | the code of both, moved beside their texts | code that has no text beside it stays where it is, and is not judged |
| an agent edits a meaning without you, or you want help to find your ideas | **the hook and the skills**, for Claude Code | `four-loops init` | other agents read the same page as before |

So *words and claims, without walls* is a sound way to stay, and so is *walls around the two ideas that matter most, and the other code as it is*.

## Tell it where your ideas lie

A few lines of `four-loops.toml` fit it to your tree. `concepts` is where the texts lie. `syncs` is the folder for what joins two ideas, and `shared` that of plain values, such as a date or a path: a project names both once it wants walls. The names of the folders are yours.

### Nothing moves

The words lie in a folder of their own, and your code stays where it is. There are no walls:

```toml
concepts = "docs/words"
```

[Take the words alone](take-the-words-alone.md) sets this up in a few minutes, for yourself or for the whole team.

### Inside the layers that you have

Your project keeps its ideas in one layer and its use cases in another. The ideas get their folders inside the first:

```toml
concepts = "src/groceries/domain"
syncs = "src/groceries/use_cases"
shared = "src/groceries/domain/shared"
```

Your layers, and your own test of them, stay as they were: [In a project cut into layers](in-a-project-cut-into-layers.md).

### A folder for each idea

A new project, or one that you are glad to rearrange:

```toml
concepts = "src"
syncs = "src/syncs"
shared = "src/shared"
```

## Go one idea at a time

A wall stands around an idea whose text you accepted and whose code lies beside it. Code that lies outside every idea's folder, the shared one apart, fails nothing, so that a project comes under its walls one idea at a time:

```mermaid
flowchart LR
  W["One word,<br/>no code moved"] --> S["Its text is accepted"]
  S --> M["Its code moves<br/>into its folder"]
  M --> N["The next idea,<br/>next week or never"]
  N --> W
```

The line `walls:` of the check counts what still lies outside, so that you see how far you are:

```text
walls: 40 files and 212 imports read, 31 files in no concept's folder
```

[Bring existing code under its concepts](bring-existing-code-under-its-concepts.md) takes you through the first two moves.

## Two projects that went opposite ways

- **Step by step**: [static-sql-lineage](https://github.com/piotr-yuxuan/static-sql-lineage) had its words first. Its code then moved into the folders of its five ideas in 35 commits, and not one of its
  answers changed on the way.
- **All at once**: [kb-mcp](https://github.com/piotr-yuxuan/kb-mcp) had [seven ideas settled](../why/written-again-from-seven-ideas.md), then was written again from them in two days.

[What it brings](../why/what-it-brings.md) has what each of them gained.

## Put a part down again

| To leave | Do this | What stays |
|---|---|---|
| the walls | take `syncs` and `shared` out of `four-loops.toml`, then run `four-loops page` | the words, their claims, your folders |
| the claims of an idea | delete its `CONCEPT.als`, then run `four-loops accept` for that idea: both are yours to do | its text and its wall |
| the hook | take its entries out of `.claude/settings.json` | the page, which every agent still reads |
| all of it | [Take it out](take-the-words-alone.md#take-it-out) | your code, as it is |

## See also

- [Your first word](../tutorials/your-first-word.md), to try the smallest part on an example.
- [How the parts work together](../why/how-the-parts-work-together.md), to see what each one catches.
