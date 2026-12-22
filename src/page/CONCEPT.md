# Page

## Purpose

Give every agent the project's words before it writes, at no cost to the owner.

## Operational principle

After an item's line changes, the page, one line per concept between markers in `AGENTS.md`, and each
concept folder's `CLAUDE.md` are written again; an agent reads the page when its session starts, and a
concept's entry when it opens a file in that concept's folder; verifying fails when either is out of
step.

## State

- The lines of the page: the word, its purpose in a clause, the words to avoid with their replacements,
  its folder, what is done there.
- The folders' files.

## Actions

- write.
- verify.

## Words to use

- page

## Words to avoid

- summary: say page
- index: say page

## What it is not

Documentation for people.

## Done here and nowhere else

Writing what an agent is given before it writes.

## Generic over

Items that have a line.
