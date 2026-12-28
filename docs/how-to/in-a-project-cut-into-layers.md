# In a project cut into layers

At the end of this guide each concept has its folder inside one of your layers, and your own test of the layers passes as it did. You
need it when your project has rules of its own on where code goes: one folder for its ideas, one for its use cases, one for what
touches the disk. Follow it before you [look for the concepts](find-a-projects-concepts.md), up to the section that moves code.

The example is `groceries`, a program in Python that fills baskets with items:

```text
src/groceries/__init__.py
src/groceries/domain/basket.py
src/groceries/domain/item.py
src/groceries/use_cases/fill_basket.py
src/groceries/infrastructure/shop_api.py
tests/test_layers.py
```

`domain/` imports nothing of the program but itself. `use_cases/` imports the other two. The project's `AGENTS.md` says
so, and its test holds every module to a layer:

```python
LAYERS = {"domain", "use_cases", "infrastructure"}


class Layers(unittest.TestCase):
    def test_every_module_lies_in_a_layer(self):
        package = Path("src/groceries")
        found = {file.relative_to(package).parts[0] for file in package.rglob("*.py")}
        self.assertEqual(found - LAYERS, {"__init__.py"})
```

This is where you are going. The layers stay, the concepts' folders lie in the domain, and the use cases tie them together. Each
arrow is an import, and the walls refuse the one that ends in a cross:

```mermaid
flowchart LR
  subgraph uses["use_cases/, the synchronizations"]
    fill["fill_basket.py"]
  end
  subgraph infra["infrastructure/, outside the walls"]
    api["shop_api.py"]
  end
  subgraph domain["domain/, the concepts"]
    basket["basket/"]
    item["item/"]
    shared["shared/"]
  end
  fill --> basket
  fill --> api
  api --> item
  basket --x|"crosses a wall"| item
  basket --> shared
```

## See where four-loops and your rules disagree

Read what `four-loops init` prints. It cannot read your rules, so it takes the package for the folder of the concepts:

```console
$ four-loops init python
...
Concepts are to live in `src/groceries/`, reactions between them in `src/groceries/syncs/`, shared names in `src/groceries/shared/`, as `four-loops.toml` and the page in `AGENTS.md` now say. Where your project has rules of its own on where code goes, set the three paths by them, then run `four-loops init python` again.
...
```

An agent that obeyed the page would put the code of *Item* into `src/groceries/item/`, and your own test would refuse
it.

## Give each path a layer

Open `four-loops.toml`, and set its three paths to folders that your rules allow:

| Path | Set it to | Because |
|---|---|---|
| `concepts` | the layer of the domain | that is where your ideas already are |
| `syncs` | the layer of the use cases | a use case is what ties two ideas together, and it alone may import them both |
| `shared` | the domain's folder of plain values, if it has one | a name or a path, without meaning of its own, may be used by every concept |

`groceries` has no folder of plain values yet. It names one inside the domain, which need not exist until something goes
there:

```toml
concepts = "src/groceries/domain"
syncs = "src/groceries/use_cases"
shared = "src/groceries/domain/shared"
```

Then run `init` again. It writes the page anew, and tells Claude Code to keep agents from writing the entries there:

```console
$ four-loops init python
...
completed: .claude/settings.json
...
completed: AGENTS.md
...
$ four-loops check
claims: none
walls: 3 files and 3 imports read, 2 files in no concept's folder: src/groceries/domain/basket.py, src/groceries/domain/item.py
passed; nothing awaits the owner
```

<details><summary>Some entries are there already</summary>

Move their folders too, `git mv src/groceries/item src/groceries/domain/item`, then run `four-loops page`.

</details>

## Make the page and your own rules say one thing

Read the two texts that `AGENTS.md` now holds on where code goes, one after the other, as an agent does: your rules, and the page
between its two markers. The page says:

```text
- No concept's folder imports another's. A reaction between concepts lives in `src/groceries/use_cases/`; a name, a path or
  another value without meaning lives in `src/groceries/domain/shared/`.
```

It never speaks of `infrastructure/`, nor of what a layer may import. Your rules do, and stay in force. Change nothing
between the markers, since the next `four-loops page` would write it again. Add to your own text what ties the two:

```markdown
Every module lies in a layer of `src/groceries/`: `domain/`, `use_cases/` or `infrastructure/`.
`domain/` imports nothing of the other two. Within it, each concept has its folder, as the page below says.
```

Then look at the tools that hold your rules. The test above needs no change. Two kinds do:

- **One that lists the modules of the domain as `domain/*.py`** has to look into its folders too, `domain/**/*.py`.
- **One that names a module after its file** has to take `domain/item/__init__.py` for the module `item`.

## Move the code, one concept at a time

[Find the concepts](find-a-projects-concepts.md) and accept them. *Basket* and *Item* then have their entries in
`src/groceries/domain/basket/` and `src/groceries/domain/item/`, each beside its code:

```console
$ four-loops check
note: wall: src/groceries/domain/basket.py: the code of basket is not in its folder yet: 1 of its imports will cross a wall once it is src/groceries/domain/basket/__init__.py
note: wall: src/groceries/domain/item.py: the code of item is not in its folder yet: 0 of its imports will cross a wall once it is src/groceries/domain/item/__init__.py
...
passed; nothing awaits the owner
```

Move the one with no import to mend:

```console
$ git mv src/groceries/domain/item.py src/groceries/domain/item/__init__.py
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
```

It is still `groceries.domain.item` for whoever imports it, so no import of it changes, and your test of the layers passes.
The relative imports of the file itself, if it has any, each gain a dot: `from .shared import name` becomes
`from ..shared import name`. Only the domain's part of *Item* has moved. Asking the shop for an item stays in
`infrastructure/`.

Then move *Basket*, which has one import to mend:

```console
$ git mv src/groceries/domain/basket.py src/groceries/domain/basket/__init__.py
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
$ four-loops check
error: wall: src/groceries/domain/basket/__init__.py:1: `groceries.domain.item.Item` crosses the wall between basket and item. ...
...
```

Your layers had nothing against it, since both files are in the domain. The wall is finer: it asks whether a basket has to
know what an item is. This one only asks whether it holds the item already, so it can hold anything, and the import goes:

```python
class Basket[Item]:
    def __init__(self):
        self.items: list[Item] = []

    def put(self, item: Item):
        if item not in self.items:
            self.items.append(item)
```

The use case, which knows both, puts items into it as before. [Mend an import that crosses a
wall](mend-an-import-that-crosses-a-wall.md) has the other cases. [Bring existing code under its
concepts](bring-existing-code-under-its-concepts.md) tells how to go on from there, and when to stop.

## Keep your own check of the layers

Run it beside `four-loops check`: neither does the work of the other. With these paths, the walls hold inside the domain, and
between the domain and the use cases:

| An import | The walls | Your own rules |
|---|---|---|
| from a concept to another | refuse it | may allow it: both are in the domain |
| from a concept to a use case | refuse it | refuse it too |
| from a concept to `infrastructure/` | say nothing: that folder is no concept's | refuse it |
| from a use case to anything | allow it | decide |
| from `infrastructure/` to anything | do not read it: the folder is under none of the three paths | decide |

The count of the check, `3 files and 3 imports read`, leaves `infrastructure/` out for the same reason, and [the
hook](../reference/hook.md) says nothing of a name that an agent adds there. `four-loops ask` does read it:

```console
$ four-loops ask item
*Item* (src/groceries/domain/item/) owns *Item*: know an item again, whatever the shop calls it
names that hold it (methods and constants are not read):
src/groceries/domain/item/__init__.py:1: item (file, in Item)
src/groceries/domain/item/__init__.py:5: Item (class, in Item)
src/groceries/infrastructure/shop_api.py:6: fetch_item (function)
```

## Decide whether to go further

You can stop here for good. What each idea means has one place, and what each idea asks of the shop is still in another. If you are in
doubt, stay with the layers: the entries, their claims and the questions serve you as well either way.

<details><summary>What it takes to give each concept one folder across the layers</summary>

`src/groceries/item/` would hold what an item is and how the shop is asked for it. Whoever changes an idea then finds all of it
together, and the walls see all of it. It costs more than this guide does:

- every import of what moves changes, in the code and in the tests;
- the rules on layers, and what holds the project to them, have to be written again for the inside of each folder;
- a file that serves several concepts, such as one that opens the database, has to be split or to find a place outside.

It also undoes a decision that somebody took for a reason. No agent should take that on by itself, nor because the page
seems to ask for it: it is for the owner of the project to decide.

</details>

## See also

- [The walls between concepts](../reference/walls.md): what may import what, and which imports are read.
- [Settings](../reference/settings.md): the three paths.
