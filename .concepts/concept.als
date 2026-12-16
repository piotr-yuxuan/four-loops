-- Concept: a meaning that one of the project's words stands for, with its name, its tier, the
-- store that defines it, the words that it rejects and the declarations that its entry
-- translates once it is formalized.
sig Concept {
  name: one Name,
  tier: one Tier,
  store: one Store,
  rejects: set Word,
  translates: set Declaration
}

-- Concept, part tier: what a concept is to the others.
abstract sig Tier {}
one sig Kernel, Part, Derived, Context extends Tier {}

-- Concept: a name as the code or the store writes it, and the words that it splits into.
sig Name {
  words: some Word
}

-- Concept: a word of a name.
sig Word {}

-- Concept: a name is defined once on any path of stores: a domain cannot define again a
-- concept of a store above it, while sibling domains may each define one name.
--@ four-loops/decision: P013-R1
fact OneNamePerPath {
  all disj c, d: Concept | c.name = d.name implies
    (c.store not in d.store.*above and d.store not in c.store.*above)
}

-- Concept: the concepts whose entry translates declarations; the others are provisional.
fun formalized: set Concept { { c: Concept | some c.translates } }

-- Concept: no two concepts of one store share a name.
assert OneNamePerStore { all disj c, d: Concept | c.store = d.store implies c.name != d.name }
check OneNamePerStore for 5
