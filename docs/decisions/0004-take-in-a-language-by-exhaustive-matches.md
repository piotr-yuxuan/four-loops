---
status: accepted
date: 2026-12-28
decision-makers: the owner
---
# Take in a language by an exhaustive match wherever languages differ

## Context and Problem Statement

four-loops reads Rust and Python, and is to read Clojure, TypeScript and Java. The code asked whether a file was in Rust and took it for Python
otherwise. A third language would have passed for Python in silence: the check would have told a file in Java that it was to
become `__init__.py`. The compiler named four of the places that a new language must fill, and said nothing of the others.

A language is four things to four-loops, and each has its place already. The names that a source holds are read in `src/shared/source/`; its
imports, in `src/wall/`; the project that `four-loops init` gives, in `template/`; and what is told of it, in `docs/reference/`. How should a new
language come in, so that no place is forgotten?

## Considered Options

* the question "Rust, or else Python", with one more branch for each language
* a trait that each language implements, or a registry in which each is entered
* a folder for each language, with all that four-loops knows of it
* an exhaustive `match` on the language, wherever a choice depends on it

## Decision Outcome

Chosen option: "an exhaustive `match`", because the compiler then refuses to build four-loops until each choice has an answer for the new
language. With one more language and nothing else, it names nine places.

A folder for each language, and a trait that gathers the same things, fail for one reason. How imports are judged is known to *Wall* alone,
and the names of a source are a value that every concept may read. To hold both together, the shared folder would have to know the
walls, which four-loops refuses to other projects. A registry would moreover find a missing answer as the program runs, and not as it is built.

What languages do have in common is written once, outside the `match`: how the names that an edit adds are found, and whether one place may
import another. The readers themselves are not made one, since what is an import in Clojure looks like nothing in Python.

### Consequences

* Good, because whoever adds a language is led from place to place by the compiler.
* Good, because what is known of a language in one matter is one file, `clojure.rs` beside `rust.rs` and `python.rs`.
* Bad, because to see all that four-loops does for one language, one must open several folders.
* Bad, because two languages added at the same time change the same lines, and the second must be merged by hand. They are better added one
  after the other.
* Bad, because the compiler sees the code alone. The files that show a project to be there already, such as `Cargo.toml`, are a plain list, and the
  template and the reference pages are not code: a list of what a language needs still has to be gone through.
