-- How a change of meaning waits for the owner. This file models one act of four-loops, beside
-- the concept store and not in it: an agent proposes a ruling and changes the specification
-- under it; the owner reads both, and accepts or not.
--
-- Two designs are compared. In the first, the check reads which ruling the lock names. In the
-- second, the one built, an acceptance keeps the digest of the specification that the owner
-- read, and the check compares it with the specification as it is.
module acceptance

sig Ruling { replaces: set Ruling }        -- the rulings that it is proposed to take the place of
sig Text {}                                -- the whole specification, as one of its versions

one sig Store {
  var proposed: set Ruling,
  var accepted: set Ruling,
  var superseded: Ruling -> lone Ruling,   -- a ruling, and the one that took its place
  var withdrawn: set Ruling,
  var text: one Text,                      -- the specification as it is
  var cites: lone Ruling,                  -- what the lock names: the last ruling cited
  var digests: Ruling -> Text,             -- what each acceptance keeps
  var read: set Text                       -- what the owner was shown and accepted
}

fun recorded: set Ruling {
  Store.proposed + Store.accepted + Store.superseded.Ruling + Store.withdrawn
}

pred start {
  no recorded and no Store.cites and no Store.digests
  Store.read = Store.text                  -- the empty specification of a new store
}

-- What the owner means by a store that passes.
pred sound { Store.text in Store.read }

-- The first design: the ruling that the lock names counts, itself or by the ruling that ends
-- the chain of those that took its place.
pred passesByCitation { some Store.cites implies some Store.cites.*(Store.superseded) & Store.accepted }

-- The second: the specification is one that an acceptance holds.
pred passesByDigest { some Store.digests implies Store.text in Ruling.(Store.digests) else no Store.cites }

pred sameRulings {
  proposed' = proposed and accepted' = accepted
  superseded' = superseded and withdrawn' = withdrawn
}
pred sameStore { text' = text and cites' = cites and digests' = digests and read' = read }

pred propose[r: Ruling] {
  r not in recorded and proposed' = proposed + Store -> r
  accepted' = accepted and superseded' = superseded and withdrawn' = withdrawn and sameStore
}

pred withdraw[r: Ruling] {
  r in Store.proposed and proposed' = proposed - Store -> r and withdrawn' = withdrawn + Store -> r
  accepted' = accepted and superseded' = superseded and sameStore
}

-- An agent changes the specification, to a new text or back to an old one.
pred change[t: Text, r: Ruling] {
  t != Store.text and r in Store.proposed + Store.accepted
  text' = Store -> t and cites' = Store -> r
  digests' = digests and read' = read and sameRulings
}

-- The first design alone: an agent settles a ruling by another.
pred settle[r, s: Ruling] {
  r in Store.proposed + Store.accepted and s in recorded - r - Store.superseded.Ruling
  proposed' = proposed - Store -> r and accepted' = accepted - Store -> r
  superseded' = superseded + Store -> r -> s and withdrawn' = withdrawn and sameStore
}

-- The owner's act, at a terminal: they accept a ruling, again if need be, and the rulings that
-- it was proposed to replace give way to it. They are shown the specification when the
-- lock says that it follows this ruling, and only then does the acceptance keep its digest; one
-- that they had accepted already stays accepted.
pred accept[r: Ruling] {
  r in Store.proposed + Store.accepted
  let old = r.replaces & Store.accepted - r {
    accepted' = accepted + Store -> r - Store -> old and superseded' = superseded + Store -> old -> r
  }
  proposed' = proposed - Store -> r and withdrawn' = withdrawn
  (Store.cites = r or Store.text in Store.read) implies {
    read' = read + text and digests' = digests + Store -> r -> Store.text
  } else {
    read' = read and digests' = digests
  }
  text' = text and cites' = cites
}

pred nothing { sameRulings and sameStore }

pred agent {
  nothing or (some r: Ruling | propose[r] or withdraw[r]) or (some t: Text, r: Ruling | change[t, r])
}
pred owner { some r: Ruling | accept[r] }
pred settles { some r, s: Ruling | settle[r, s] }

-- The two rules that the first design was given after a first trial.
pred oneAtATime {
  all t: Text, r: Ruling | change[t, r] implies
    all q: Store.cites | some q.*(Store.superseded) & Store.accepted or r in q.*(Store.superseded)
}
pred onlyByAccepted {
  all r, s: Ruling | settle[r, s] and r in Store.accepted implies s in Store.accepted
}

pred firstDesign { start and always ((agent or owner or settles) and oneAtATime and onlyByAccepted) }
pred secondDesign { start and always (agent or owner) }

assert CitationIsSound { firstDesign implies always (passesByCitation implies sound) }
assert DigestIsSound { secondDesign implies always (passesByDigest implies sound) }
-- No act of an agent undoes an acceptance.
assert AcceptedStays {
  secondDesign implies always all r: Store.accepted |
    agent implies after r in Store.accepted
}

check CitationIsSound for 3 but 8 steps expect 1
check DigestIsSound for 3 but 8 steps expect 0
check DigestIsSound for 4 but 10 steps expect 0
check AcceptedStays for 4 but 10 steps expect 0

-- The owner says no: the agent puts the former text back, withdraws its ruling, and the store
-- passes with no other act of the owner.
run Declined {
  secondDesign
  some r: Ruling | eventually (r in Store.proposed and not passesByDigest
    and after always not owner and eventually (r in Store.withdrawn and passesByDigest))
} for 3 but 8 steps expect 1

-- Work goes on while the owner is away: two changes, under two proposals, and one acceptance.
run AcceptedTogether {
  secondDesign
  some disj r, s: Ruling | eventually (Store.cites = r and r + s in Store.proposed and not passesByDigest
    and eventually (Store.cites = s and accept[s] and after (passesByDigest and r in Store.proposed)))
} for 3 but 8 steps expect 1
