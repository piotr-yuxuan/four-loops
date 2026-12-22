-- Acceptance: the sentences of CONCEPT.md, each stated to be broken.

-- What is accepted, known by its identity: in four-loops, an entry with its claims.
sig Item {}
-- Something that a text asks of an item, as whoever proposes it means.
sig Wish {}
-- What an item can say, word for word: the digest that is kept tells one text from every other.
sig Text { asks: set Wish }
-- Whoever acts: the owner, or anybody else, such as an agent.
sig Person {}
one sig Owner extends Person {}

-- One moment: what each item says, nothing once it is gone; what the owner last accepted; the proposal that waits.
sig State {
  says: Item -> lone Text,
  accepted: Item -> lone Text,
  proposed: Item -> lone Text
}

-- verify: the items that show as awaiting the owner.
fun awaiting[s: State]: set Item { { i: Item | s.says[i] != s.accepted[i] or some s.proposed[i] } }

-- Anybody changes an item where it lies, or removes it.
pred change[pre, post: State, i: Item] {
  post.says - i -> Text = pre.says - i -> Text
  post.accepted = pre.accepted
  post.proposed = pre.proposed
}
-- propose: anyone's. The item itself says what it said. The new text goes on from the proposal that waits, where one
-- does: it asks all that this one asked.
pred propose[pre, post: State, i: Item, t: Text] {
  pre.proposed[i].asks in t.asks
  post.says = pre.says
  post.accepted = pre.accepted
  post.proposed = pre.proposed ++ i -> t
}
-- accept: the owner's. They are shown the proposal where one waits, else the item, and the item then says it.
pred accept[pre, post: State, who: Person, i: Item] {
  who = Owner
  let shown = (some pre.proposed[i] implies pre.proposed[i] else pre.says[i]) {
    post.says = pre.says - i -> Text + i -> shown
    post.accepted = pre.accepted - i -> Text + i -> shown
  }
  post.proposed = pre.proposed - i -> Text
}
-- decline: the owner's. The proposal goes, where one waits.
pred decline[pre, post: State, who: Person, i: Item] {
  who = Owner
  post.says = pre.says
  post.accepted = pre.accepted
  post.proposed = pre.proposed - i -> Text
}
-- Any action, and any change of an item, by whoever acts.
pred step[pre, post: State, who: Person] {
  (some i: Item | change[pre, post, i]) or
  (some i: Item, t: Text | propose[pre, post, i, t]) or
  (some i: Item | accept[pre, post, who, i]) or
  (some i: Item | decline[pre, post, who, i])
}

-- "only the owner accepts"
assert OnlyTheOwnerAccepts {
  all pre, post: State, who: Person - Owner | step[pre, post, who] implies post.accepted = pre.accepted
}
check OnlyTheOwnerAccepts for 4

-- "After the owner accepts an item at a terminal, any change to it shows as awaiting the owner"
assert AnyChangeShows {
  all a, b, c: State, who: Person, i: Item |
    accept[a, b, Owner, i] and step[b, c, who] and c.says[i] != b.says[i] implies i in awaiting[c]
}
check AnyChangeShows for 4

-- "until they accept it again"
assert AcceptingEndsIt {
  all pre, post: State, i: Item | accept[pre, post, Owner, i] implies i not in awaiting[post]
}
check AcceptingEndsIt for 4

-- "any change to it shows as awaiting the owner, without failing the build, until they accept it again or it is undone"
-- Nobody but the owner ends the waiting of a change, unless the item says again what they accepted.
assert UntilAcceptedOrUndone {
  all a, b, c, d: State, other: Person - Owner, i: Item |
    accept[a, b, Owner, i] and change[b, c, i] and i in awaiting[c] and step[c, d, other] and i not in awaiting[d]
      implies d.says[i] = b.says[i]
}
check UntilAcceptedOrUndone for 4

-- "For each item, the proposal that waits, if any"
-- Once something is proposed for an item, the item awaits the owner, whatever anybody else does.
assert AProposalWaits {
  all a, b, c: State, who: Person - Owner, i: Item, t: Text |
    propose[a, b, i, t] and step[b, c, who] implies i in awaiting[c]
}
check AProposalWaits for 4

-- "For each item, the proposal that waits, if any: whoever proposes next goes on from it."
-- Two agents propose for one item in one night: the owner finds what each asked. That whoever proposes goes on from the
-- proposal that waits is a condition of propose, and so assumed here, not found: no program holds them to it. What is
-- found is that nothing else that anybody but the owner does loses a proposal.
assert EachProposalWaits {
  all pre, post: State, who: Person - Owner, i: Item | step[pre, post, who] and some pre.proposed[i] implies
    some post.proposed[i] and pre.proposed[i].asks in post.proposed[i].asks
}
check EachProposalWaits for 4

-- "an agent may propose a change"
-- To propose is not to change: the owner's yes makes the item say what was proposed, and their no leaves it as it
-- was, edited in place or not.
assert TheOwnerDecides {
  all a, b, c: State, i: Item, t: Text | propose[a, b, i, t] implies {
    accept[b, c, Owner, i] implies c.says[i] = t and c.accepted[i] = t
    decline[b, c, Owner, i] implies c.says = a.says and c.accepted = a.accepted and no c.proposed[i]
  }
}
check TheOwnerDecides for 4

-- "After the owner accepts an item at a terminal, any change to it shows as awaiting the owner, without failing
-- the build, until they accept it again"
run Story {
  some disj a, b, c, d: State, i: Item |
    accept[a, b, Owner, i] and i not in awaiting[b] and
    change[b, c, i] and i in awaiting[c] and
    accept[c, d, Owner, i] and i not in awaiting[d] and d.says[i] != b.says[i]
} for 4
