-- Specification: a declaration of the specification, in the store whose file declares it.
sig Declaration {
  store: one Store
}

-- Specification: a fact or an assertion, in the store whose file holds it, with the
-- declarations that it names and the decisions that it cites.
sig Fact {
  store: one Store,
  names: set Declaration,
  cites: set Decision
}

-- Specification, part tie: a fact of a file of ties, which holds domains together.
sig Tie in Fact {}

-- Specification: a fact names the declarations of its own store and of the stores above it,
-- never a sibling's; only a tie names those of several domains.
--@ four-loops/decision: P013-R1
fact OwnStoresOnly {
  all f: Fact - Tie | f.names.store in f.store.*above
}
