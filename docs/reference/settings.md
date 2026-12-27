# Settings

`four-loops.toml` marks the root of a project of four-loops, and says where its concepts are. The
folders and the page's file are paths from it, inside the project.

```toml
concepts = "src"
syncs = "src/syncs"
shared = "src/shared"
page = "AGENTS.md"

[claims]
scope = 3
confirm_scope = 5
solver = "minisat"
timeout = 60
```

| Key | Default | Meaning |
|---|---|---|
| `concepts` | required | The folder below which concepts are found. It must exist. |
| `syncs` | none | The folder of the synchronizations, the reactions between concepts, and of their [`TIES.als`](claims.md#claims-across-concepts), where there is one. It may not exist yet. |
| `shared` | none | The folder of names, paths and other values without meaning. It may not exist yet. |
| `page` | `"AGENTS.md"` | The file that holds [the page](page.md#where-the-page-stands), any but `four-loops.toml` itself. It may not exist yet. |
| `[claims] scope` | `3` | How many atoms each signature has in the checks that four-loops derives. |
| `[claims] confirm_scope` | `5` | The scope at which a derived check that failed is tried again before it fails. |
| `[claims] solver` | `"minisat"` | The solver, by Alloy's identifier: `minisat` or `sat4j`. |
| `[claims] timeout` | `60` | The seconds that one command of Alloy may take. Past them, it has no verdict. |

A key that is not in this table is an error, which names it.

## Words without walls

`syncs` and `shared` go together: the settings name both, or neither. A project that names neither has words and no
[walls](walls.md), because its code does not lie in the concepts' folders:

```toml
concepts = "docs/words"
```

Its [page](page.md#the-page-of-a-project-without-walls) then says nothing of where code goes, `check` reads no import and no
`TIES.als`, which would lie in the folder `syncs`, and [the hook](hook.md) says nothing of a name. All else is the same.
One of the two without the other is an error:

```text
error: four-loops.toml: it names `syncs` and not `shared`: name both, or neither where the project has words and no walls
```

## Where the project is

The project is that of the nearest folder, the current one or one above it, that holds a
`four-loops.toml`. The search stops at the root of a git repository, so that a worktree is a project
of its own.

## Which folders are concepts

A folder below `concepts`, at any depth, is a concept's when it holds a `CONCEPT.md`, or a
`CONCEPT.proposed.md` ([the entry](entry.md)). The folder `concepts` itself is none. A `CONCEPT.md`
elsewhere, in a template or an example, is an ordinary file.

Files are found as git sees the tree: what git ignores is left out, and so is another repository
inside the project.
