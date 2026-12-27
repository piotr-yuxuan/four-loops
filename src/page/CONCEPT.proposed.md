# Page

## Purpose

Give every agent the project's words before it writes, at no cost to the owner.

## Operational principle

After an item's line changes, the page, one line per concept between markers in `AGENTS.md` or in the
file that the project names instead, is written again, and so is each concept folder's `CLAUDE.md`, where
those folders hold the project's code; an agent reads the page when its session starts, and a concept's
entry when it opens a file in that concept's folder; verifying names what is out of step, and the lines
left in `AGENTS.md`, and nowhere else, once the project names another file.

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
