# Settings

`four-loops.toml` marks the root of a project of four-loops, and says where its concepts are. The
folders are paths from the file, inside the project.

```toml
concepts = "src"
syncs = "src/syncs"
shared = "src/shared"

[claims]
scope = 3
confirm_scope = 5
solver = "minisat"
timeout = 60
```

| Key | Default | Meaning |
|---|---|---|
| `concepts` | required | The folder below which concepts are found. It must exist. |
| `syncs` | required | The folder of the synchronizations, the reactions between concepts, and of their [`TIES.als`](claims.md#claims-across-concepts), where there is one. It may not exist yet. |
| `shared` | required | The folder of names, paths and other values without meaning. It may not exist yet. |
| `[claims] scope` | `3` | How many atoms each signature has in the checks that four-loops derives. |
| `[claims] confirm_scope` | `5` | The scope at which a derived check that failed is tried again before it fails. |
| `[claims] solver` | `"minisat"` | The solver, by Alloy's identifier: `minisat` or `sat4j`. |
| `[claims] timeout` | `60` | The seconds that one command of Alloy may take. Past them, it has no verdict. |

A key that is not in this table is an error, which names it.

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
