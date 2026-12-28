# Turn a glossary into entries

At the end of this guide the definitions of your project's glossary stand in [entries](../reference/entry.md) that you accepted, no
idea is defined in two places, and a test that reads the glossary still passes. You need it when a file such as `docs/concepts.md`, or
a part of `AGENTS.md`, says already what the ideas of the project are. The sitting is that of [find a project's
concepts](find-a-projects-concepts.md): read it first, since this guide gives only what differs.

The example is `groceries`, whose `docs/concepts.md` defines *basket*, *pantry* and *order*. The first lines of its `AGENTS.md` send
every agent there.

At each moment one text alone counts for a concept:

```mermaid
flowchart LR
  G["The glossary counts, and a proposal waits"] -->|"you accept"| E["The entry counts, and the glossary keeps a link and the list of types"]
  E -->|"its code moves into its folder"| F["The entry counts, and the folder says which types are its own"]
```

## Have the definitions carried over

Type `/concept-design`, as for any sitting. The agent does not ask you for a list of words. It carries each definition, in the
glossary's words, into the proposal of an entry, and asks you only about what the glossary leaves open, contradicts or lacks.

An entry is not laid out as a glossary is, so look for each thing where it now stands:

| The glossary holds | Where it goes |
|---|---|
| what a thing is: "an order is what somebody has bought" | on the line of its word, under *Words to use*: `- order: what somebody has bought` |
| what it is for, often not said at all | under *Purpose*; where the glossary never said it, the sentence is the agent's own, and the agent tells you so |
| a list of the types or functions of the code | it stays in the glossary: an entry has no place for it |
| scenarios, one after the other | they stay in the glossary, but for the one story that the entry tells |

## Read what was shortened, then accept

Read the agent's last message beside the old glossary before you run `four-loops accept`, which shows you the entry and not the
glossary:

- **The sentences that it shortened or left out.** An entry is shorter than a long definition.
- **The purposes**, with the most care: they may be new to you.

## Take the definitions out of the glossary

Once you have accepted an entry, have its definition taken out of the glossary, with its words to use and to avoid, and a link to
the entry put in its place, here to `src/groceries/order/CONCEPT.md`. In the same commit, have each line of `AGENTS.md` that leads to the
old definition changed: the agent's last message names them. Otherwise the next agent finds two answers to what an order is.

## Where a test reads the glossary

Suppose that `docs/concepts.md` also lists the types of each concept, and that a test refuses a type that is not listed:

```python
def test_every_type_belongs_to_a_concept(self):
    listed = re.findall(r"`(\w+)`", Path("docs/concepts.md").read_text())
    for file in Path("src/groceries").rglob("*.py"):
        for name in re.findall(r"^class (\w+)", file.read_text(), re.MULTILINE):
            self.assertIn(name, listed, file)
```

Go concept by concept, and the test passes after each step:

1. **While the entry of *Order* waits, change nothing.** The glossary counts, and the test reads it as before.
2. **Once you have accepted it, take out the definition of *Order*, and leave the list of its types.** The code has not moved, and only
   that list says yet which types are part of *Order*, `CartTransaction` and `PurchaseStatus` among them.
3. **When the code of *Order* [moves into its folder](bring-existing-code-under-its-concepts.md), take its types off the
   list.** The folder now says where they belong. Change the test in the same commit, so that it takes the folder's word:

   ```python
   def test_every_type_belongs_to_a_concept(self):
       listed = re.findall(r"`(\w+)`", Path("docs/concepts.md").read_text())
       for file in Path("src/groceries").rglob("*.py"):
           if (file.parent / "CONCEPT.md").exists():
               continue
           for name in re.findall(r"^class (\w+)", file.read_text(), re.MULTILINE):
               self.assertIn(name, listed, file)
   ```

The test needs that change once, with the first concept that moves. When the last one has moved, the glossary holds its
scenarios and what belongs to no concept. If your code stays in [layers](in-a-project-cut-into-layers.md), the types
outside the domain stay on the list for good, and so does the glossary.

## See also

- [Change what a concept means](change-what-a-concept-means.md): what your yes does, and how to decline.
- [The entry of a concept](../reference/entry.md): each section, and what it holds.
