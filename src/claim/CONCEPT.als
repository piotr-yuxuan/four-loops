-- Claim: the sentences of CONCEPT.md, each stated to be broken.

-- One world that the solver can build, up to its scope: a few things, and what is true of them.
sig World {}
-- What has claims, as it stands, by the worlds that it allows: once it changes, it is another item here.
sig Item { allows: set World }
-- A sentence of an item, stated: it is false in some worlds.
sig Claim { of: one Item, falseIn: set World }

-- One moment: the claims stated; the solver's verdict on each, that it holds or the counterexample that
-- breaks it; the items that a derived check found to allow no world at all.
sig State {
  stated: set Claim,
  held: set Claim,
  counterexample: Claim -> lone World,
  impossible: set Item
}

-- What is true at every moment: what is said to hold is stated, and false in no world that its item allows.
pred sound[s: State] {
  s.held in s.stated
  no c: s.held | some c.of.allows & c.falseIn
}

-- state: a sentence becomes a claim, which nobody has tried yet.
pred state_claim[pre, post: State, c: Claim] {
  post.stated = pre.stated + c
  post.held = pre.held
  post.counterexample = pre.counterexample
  post.impossible = pre.impossible
}
-- check: the solver tries each claim of an item in every world that the item allows. One of the derived checks,
-- consistent, asks whether it allows any.
pred check_claims[pre, post: State, i: Item] {
  let tried = pre.stated & of.i {
    post.held = pre.held - tried + { c: tried | no i.allows & c.falseIn }
    all c: tried | post.counterexample[c] in i.allows & c.falseIn
    all c: tried | some i.allows & c.falseIn implies some post.counterexample[c]
    post.counterexample - tried -> World = pre.counterexample - tried -> World
  }
  post.impossible = pre.impossible - i + { odd: i | no odd.allows }
  post.stated = pre.stated
}
-- Any action of the concept.
pred step[pre, post: State] {
  (some c: Claim | state_claim[pre, post, c]) or (some i: Item | check_claims[pre, post, i])
}

-- "Find where a definition is at odds with itself"
-- It is when it allows a world in which one of its claims is false, and also when it allows none, since every
-- claim then holds for nothing. What was said before counts for nothing: the item may have changed since.
assert OddsAreFound {
  all pre, post: State, i: Item |
    check_claims[pre, post, i] and (no i.allows or some i.allows & (pre.stated & of.i).falseIn)
      implies i in post.impossible + post.counterexample.World.of
}
check OddsAreFound for 4

-- "a claim that breaks yields a counterexample"
assert CounterexampleIsReal {
  all pre, post: State, i: Item, c: pre.stated & of.i |
    check_claims[pre, post, i] and c not in post.held
      implies some post.counterexample[c] and post.counterexample[c] in i.allows & c.falseIn
}
check CounterexampleIsReal for 4

-- "a claim is kept, whether it holds or breaks, until its sentence changes"
-- What is said to hold does, and is said to hold still. This claims the first part of the sentence alone: no action here
-- changes a sentence, so that a claim kept after its sentence changed would break nothing.
assert ClaimsAreKept {
  all pre, post: State |
    sound[pre] and step[pre, post] implies sound[post] and pre.held in post.held and pre.stated in post.stated
}
check ClaimsAreKept for 4

-- "After the owner states a sentence of an entry as a claim in the concept's `.als`, the solver tries to break it"
run Story {
  some disj a, b, c, d: State, disj x, y: Claim |
    x.of = y.of and no a.stated + a.held and no a.counterexample and
    state_claim[a, b, x] and state_claim[b, c, y] and check_claims[c, d, x.of] and
    x in d.held and some d.counterexample[y]
} for 4
