# Wall

## Purpose

Give each concept one place in the code, so that an idea is neither scattered nor copied unseen.

## Operational principle

After code in one concept's folder imports another concept's, verifying names the import and says where
it belongs: a reaction between concepts in the synchronizations' folder, an identity or a meaning-free
value in the shared folder; a value with a meaning stays where it is, and a synchronization hands it over.

## State

- The concept folders, the synchronizations' folder and the shared folder.
- The folder that each file lies in. In Clojure, a file beside one of these folders that bears the folder's name,
  `order.clj` beside `order/`, counts as lying in it, since a move there would give another name to all that
  it holds.
- The imports between files. In Clojure, a keyword written with the whole, dotted name of another file's namespace,
  `:groceries.order/paid`, is one too, though it loads nothing.

## Actions

- declare a folder.
- verify.
- write the walls' configuration: an import-linter contract for Python.

## Words to use

- wall
- folder
- synchronization
- shared

## Words to avoid

- layer
- home: say folder, since it is retired

## What it is not

A package boundary chosen for build speed.

## Done here and nowhere else

Deciding whether one file may import another.

## Generic over

Folders and files.
