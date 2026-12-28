-- Advice: the sentences of CONCEPT.md, each stated to be broken.

-- A word, which an item may own or avoid, and a name hold.
sig Word {}
-- What owns or avoids words: in four-loops, a concept.
sig Item { words: set Word }
-- What a name is given to.
abstract sig Kind {}
one sig Type, Module, File, Function extends Kind {}
-- A top-level name, by its kind and the words that it holds.
sig Name { kind: Kind, holds: set Word }

-- One moment of a turn: the names that the agent has added in it; the remarks, each on a name and the item whose
-- word it holds; the names of which the agent has said why they stay.
sig State {
  added: set Name,
  remarks: Name -> Item,
  explained: set Name
}

-- The items whose words a name holds.
fun met[n: Name]: set Item { words.(n.holds) }
-- The items of which the agent is told for a name: none for a function's.
fun told[n: Name]: set Item { n.kind = Function implies none else met[n] }
-- What is true at every moment: each type, module and file added has its remarks, and there is no other.
pred sound[s: State] { s.remarks = { n: s.added & kind.(Type + Module + File), i: met[n] } }
-- follow up: the names that the agent is asked to mend or to explain, at the end of its turn.
fun asked[s: State]: set Name { s.remarks.Item - s.explained }

-- advise: the agent has added a name, and is told what its words mean here, unless it is a function's.
pred add[pre, post: State, n: Name] {
  post.added = pre.added + n
  post.remarks = pre.remarks + n -> told[n]
  post.explained = pre.explained
}
-- The agent mends a name: another takes its place, which is a name added like any other.
pred mend[pre, post: State, n, m: Name] {
  post.added = pre.added - n + m
  post.remarks = pre.remarks - n -> Item + m -> told[m]
  post.explained = pre.explained - n
}
-- The agent says why a name stays.
pred explain[pre, post: State, n: Name] {
  post.added = pre.added
  post.remarks = pre.remarks
  post.explained = pre.explained + n
}
-- Anything that the agent does in its turn.
pred step[pre, post: State] {
  (some n: Name | add[pre, post, n]) or
  (some n, m: Name | mend[pre, post, n, m]) or
  (some n: Name | explain[pre, post, n])
}

-- "after it adds a type, a module or a file whose name holds a word that a concept owns or avoids, it is told"
-- The name of a function is added like any other, and gets no remark.
assert ItIsTold {
  all pre, post: State | sound[pre] and step[pre, post] implies sound[post]
}
check ItIsTold for 4

-- "a remark still standing asks it to mend the name or to say why it stays"
-- A name is asked about until that very name is mended or explained, and no more after that.
assert EachNameAnswersForItself {
  all pre, post: State, n: Name {
    explain[pre, post, n] implies n not in asked[post]
    all other, m: Name - n |
      (add[pre, post, other] or mend[pre, post, other, m] or explain[pre, post, other])
        implies (n in asked[post] iff n in asked[pre])
  }
}
check EachNameAnswersForItself for 4

-- "at the end of its turn, a remark still standing asks it to mend the name or to say why it stays"
run Story {
  some disj a, b, c, d: State, disj n, m: Name |
    no a.added and no a.remarks and no a.explained and
    add[a, b, n] and add[b, c, m] and n + m in asked[c] and mend[c, d, n, Name - n - m] and asked[d] = m
} for 4 but exactly 3 Name
