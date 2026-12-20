-- Store: a store of concepts, the root store or a domain's, with the store above it.
sig Store {
  above: lone Store
}

-- Store, part state: whether the store is open or frozen, which the root's lock records for
-- every store.
abstract sig State {}
one sig Open, Frozen extends State {}

-- Store, part lock: the root's record of the state, and of the ruling that authorized the
-- specification as recorded.
one sig Lock {
  state: one State,
  ruling: lone Ruling
}

-- Store: one root store, at the top; a domain's store lies below it, never below itself.
--@ four-loops/decision: P013-R1
fact OneRoot {
  one s: Store | no s.above
  no s: Store | s in s.^above
}

-- Store: once there is a specification, the lock records a ruling that authorizes it.
--@ four-loops/decision: P013-R1
fact Authorized {
  some Declaration implies (one Lock.ruling and Lock.ruling in authorizing)
}

-- Store: the root store, which holds the lock, the settings and the records.
fun root: set Store { { s: Store | no s.above } }

-- Store: every other store lies below the root.
assert RootAboveEveryStore { all s: Store - root | root in s.^above }
check RootAboveEveryStore for 5
