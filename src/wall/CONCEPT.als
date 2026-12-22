-- Wall: the sentences of CONCEPT.md, each stated to be broken.

-- A folder of the code. One is the synchronizations', and one the shared folder.
sig Folder {}
one sig Syncs, Shared extends Folder {}
-- A source file.
sig File {}

-- One moment: the concept folders; the folder that each file lies in; the imports between files.
sig State {
  concepts: set Folder - Syncs - Shared,
  lies: File -> one Folder,
  imports: File -> File
}

-- verify: the imports that it names, those that lead from a concept's folder, or from the shared one, to
-- another concept's or to the synchronizations'.
fun named[s: State]: File -> File {
  { a: File, b: s.imports[a] |
    s.lies[a] in s.concepts + Shared and s.lies[b] in s.concepts + Syncs - s.lies[a] }
}

-- declare a folder: it is a concept's from now on.
pred declare[pre, post: State, f: Folder - Syncs - Shared] {
  post.concepts = pre.concepts + f
  post.lies = pre.lies
  post.imports = pre.imports
}
-- Code is edited: a file imports what it likes.
pred edit[pre, post: State, a: File] {
  post.imports - a -> File = pre.imports - a -> File
  post.concepts = pre.concepts
  post.lies = pre.lies
}
-- A file moves to another folder, and takes its imports along.
pred move[pre, post: State, a: File, f: Folder] {
  post.lies = pre.lies ++ a -> f
  post.concepts = pre.concepts
  post.imports = pre.imports
}

-- "After code in one concept's folder imports another concept's, verifying names the import"
-- An import within one concept's folder is not named.
assert EachCrossingIsNamed {
  all s: State, a: File, b: s.imports[a] |
    s.lies[a] + s.lies[b] in s.concepts implies (a -> b in named[s] iff s.lies[a] != s.lies[b])
}
check EachCrossingIsNamed for 5

-- "says where it belongs: a reaction between concepts in the synchronizations' folder, an identity or a
-- meaning-free value in the shared folder"
assert ItBelongsThere {
  all pre, post: State, a, b: File |
    a -> b in named[pre] and (move[pre, post, a, Syncs] or move[pre, post, b, Shared])
      implies a -> b not in named[post]
}
check ItBelongsThere for 5

-- "so that an idea is neither scattered nor copied unseen"
-- Where each file lies in one of the folders of State: of code that lies in no such folder, the entry says nothing.
-- This claims less than the sentence: no chain of imports leads round a wall. An idea copied by hand from one folder
-- to another imports nothing, so that neither this claim nor verifying sees it.
assert NoWayRound {
  all s: State, a: File, b: a.^(s.imports) |
    no named[s] and s.lies[File] in s.concepts + Syncs + Shared and s.lies[a] in s.concepts
      implies s.lies[b] in s.lies[a] + Shared
}
check NoWayRound for 5

-- "After code in one concept's folder imports another concept's, verifying names the import"
run Story {
  some disj a, b, c, d: State, disj f, g: Folder - Syncs - Shared, disj x, y: File |
    x -> f + y -> g in a.lies and no a.imports and f in a.concepts and g not in a.concepts and
    declare[a, b, g] and edit[b, c, x] and named[c] = x -> y and move[c, d, y, Shared] and no named[d]
} for 4
