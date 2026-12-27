-- Page: the sentences of CONCEPT.md, each stated to be broken.

-- What has a line: in four-loops, a concept.
sig Item {}
-- What a line can say. The file of an item's folder is written and verified with its line, and counts as part of it.
sig Line {}
-- Whoever is given the page before it writes.
sig Agent {}

-- One moment: the line that each item should have, none once it is gone; the lines of the page; those that each
-- agent has read.
sig State {
  line: Item -> lone Line,
  page: Item -> Line,
  given: Agent -> Item -> Line
}

-- verify: the items whose line is out of step.
fun out_of_step[s: State]: set Item { { i: Item | s.page[i] != s.line[i] } }

-- The line that an item should have changes, or goes with the item.
pred change[pre, post: State, i: Item] {
  post.line - i -> Line = pre.line - i -> Line
  post.page = pre.page
  post.given = pre.given
}
-- write: the page is written again, whole.
pred write[pre, post: State] {
  post.page = pre.line
  post.line = pre.line
  post.given = pre.given
}
-- An agent's session starts, and it reads the page.
pred start[pre, post: State, a: Agent] {
  post.given = pre.given - a -> Item -> Line + a -> pre.page
  post.line = pre.line
  post.page = pre.page
}

-- "verifying names what is out of step"
-- Where it names nothing, an agent that starts is given each item's line as it should be, and no other.
assert WhatPassesIsInStep {
  all pre, post: State, a: Agent |
    no out_of_step[pre] and start[pre, post, a] implies post.given[a] = pre.line
}
check WhatPassesIsInStep for 4

-- "After an item's line changes, the page, one line per concept between markers in `AGENTS.md` or in the file that
-- the project names instead, is written again, and so is each concept folder's `CLAUDE.md`, where those folders hold
-- the project's code"
assert WrittenAgainItPasses {
  all pre, post: State | write[pre, post] implies no out_of_step[post]
}
check WrittenAgainItPasses for 4

-- "an agent reads the page when its session starts"
run Story {
  some disj a, b, c, d: State, i: Item, x: Agent |
    no out_of_step[a] and change[a, b, i] and i in out_of_step[b] and
    write[b, c] and start[c, d, x] and some d.given[x][i] and d.given[x] != a.line
} for 4
