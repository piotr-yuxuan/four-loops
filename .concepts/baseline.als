-- Baseline: the names accepted under each rule when four-loops was adopted.
one sig Baseline {
  accepts: Rule -> Name
}

-- Baseline: what the sweep fails on, by rule and name: a name that a type of that name breaks
-- the rule with, and that the baseline does not accept.
fun violations: Rule -> Name {
  { r: Rule, n: Name | some t: r.breaks | t.name = n and n not in r.(Baseline.accepts) }
}
