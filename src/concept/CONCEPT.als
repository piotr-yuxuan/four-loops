-- Concept: the sentences of CONCEPT.md, each stated to be broken.

-- An idea of the project, known by its identity, whatever its entry says.
sig Concept {}
-- What an entry can say, as one whole: purpose, story, state, actions and words.
sig Entry {}
-- Whoever writes or reads: the owner, or anybody else, person or agent.
sig Person {}
one sig Owner extends Person {}

-- One moment: the entry in each concept's folder; what each reader found when they last read it there.
sig State {
  entry: Concept -> lone Entry,
  found: Person -> Concept -> lone Entry
}

-- define, or revise: the owner's. This entry stands in the concept's folder, in place of any other.
pred define[pre, post: State, who: Person, c: Concept, e: Entry] {
  who = Owner
  post.entry = pre.entry ++ c -> e
  post.found = pre.found
}
-- retire: the owner's. The entry goes.
pred retire[pre, post: State, who: Person, c: Concept] {
  who = Owner
  post.entry = pre.entry - c -> Entry
  post.found = pre.found
}
-- read: any reader's.
pred read[pre, post: State, who: Person, c: Concept] {
  post.entry = pre.entry
  post.found = pre.found - who -> c -> Entry + who -> c -> pre.entry[c]
}
-- Any action, by whoever acts.
pred step[pre, post: State, who: Person] {
  (some c: Concept, e: Entry | define[pre, post, who, c, e]) or
  (some c: Concept | retire[pre, post, who, c]) or
  (some c: Concept | read[pre, post, who, c])
}

-- "State, in the owner's words, what each idea of a project is for"
assert InTheOwnersWords {
  all pre, post: State, who: Person - Owner | step[pre, post, who] implies post.entry = pre.entry
}
check InTheOwnersWords for 4

-- "after the owner revises it, every reader finds the revision"
-- Once the owner has retired it, a reader finds nothing.
assert EveryReaderFindsIt {
  all a, b, c, d: State, other: Person - Owner, reader: Person, k: Concept |
    step[b, c, other] and read[c, d, reader, k] implies {
      all e: Entry | define[a, b, Owner, k, e] implies d.found[reader][k] = e
      retire[a, b, Owner, k] implies no d.found[reader][k]
    }
}
check EveryReaderFindsIt for 4

-- "After the owner defines a concept in its folder's `CONCEPT.md`, every later reader, person or agent, finds
-- there its purpose"
run Story {
  some disj a, b, c, d, e: State, k: Concept, disj first, second: Entry, reader: Person - Owner |
    no a.entry and no a.found and
    define[a, b, Owner, k, first] and read[b, c, reader, k] and c.found[reader][k] = first and
    define[c, d, Owner, k, second] and read[d, e, reader, k] and e.found[reader][k] = second
} for 4 but 5 State
