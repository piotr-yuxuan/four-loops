---
status: proposed
date: 2026-12-28
decision-makers: the owner
---
# Follow a dotted name by what the files declare, never by their paths

## Context and Problem Statement

An import in Rust or in Python leads to a file by its path: `crate::order::session` is `src/order/session.rs`, from the root of a crate that a
`lib.rs` marks. In Clojure an import is a dotted name, `groceries.order.session`, and no file marks the folder from which it is
counted: it may be `src/`, `src/clj/`, `core/src/` or `test/`, as a build file says that is a program itself. How does the check find the file to which such a
name leads?

## Considered Options

* the end of the path: `groceries.order` is whatever ends with `groceries/order.clj`
* the folders of sources, read in `deps.edn` or `project.clj`, or named in `four-loops.toml`
* what each file declares: the `ns` at its head

## Decision Outcome

Chosen option: "what each file declares", because it is what Clojure itself holds to, and because it held where the paths did not. In 13 projects
in Clojure, the ends of the paths led to a wrong file 206 times of 1,222. The declarations missed none of the 7,673 names that a second reader, written apart, found
required in 3,421 files.

Every source that git sees is known, wherever it lies, and not only those that the check judges. Where some were left out, 31 of the 76 crossings
told in one project were false: the names led to classes written in Java, in a folder of their own.

Three things follow.

* **The nearest file counts where several declare one name.** They are nearly always examples or copies, each of which means its own.
* **Each file is read whole for its `ns`.** To read its head alone is some ten times faster. It lost the namespace, without a word, of a file whose
  `ns` stands after a `(comment ...)` that holds another. All the 234 files of a large project take 0.15 s, so that this can wait until a
  measure asks for it.
* **A name that no file declares is another library's.** Nothing tells a namespace that is generated, and that git ignores, from one of a library.

A class written in Java is the exception. Its source is not read, and it is known by the end of its path. Once four-loops reads Java, the
`package` line of the file is to take its place.

### Consequences

* Good, because no setting has to say where the sources lie.
* Good, because a language to come can be read in the same way, by the `package` line in Java and by `tsconfig.json` in TypeScript.
* Bad, because a check reads files that it does not judge, and stops where one of them cannot be read.
* Bad, because a file whose `ns` cannot be read is the target of no import, until it is mended.
