-- Decision: a record of what was decided or of what is still to decide, with the decisions
-- that it cites, the one that superseded or settled it, and the names that it retires.
abstract sig Decision {
  cites: set Decision,
  by: lone Decision,
  retires: set Name
}

-- Decision: a ruling, what was decided.
sig Ruling extends Decision {}

-- Decision: an open question, what is still to decide.
sig OpenQuestion extends Decision {}

-- Decision: the statuses of a decision; one in none of them is open.
sig Accepted, Superseded in Ruling {}
sig Settled in OpenQuestion {}
sig Withdrawn in Decision {}

-- Decision: recorded while the store was frozen, until the owner acknowledges it.
sig Pending in Decision {}

-- Decision: a decision has one status, and a superseded ruling names what superseded it.
--@ four-loops/decision: P013-R1
fact OneStatus {
  no Accepted & Superseded
  no (Accepted + Superseded + Settled) & Withdrawn
  all r: Superseded | some r.by
}

-- Decision: only an accepted ruling that is not pending authorizes a change to the
-- specification.
fun authorizing: set Ruling { Accepted - Pending }

-- Decision: the names that accepted rulings retire for good, pending or not.
fun retiredNames: set Name { Accepted.retires }
