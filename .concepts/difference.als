-- Difference: a known difference between the code and the specification, with the concepts
-- that it names, its class, its disposition and the decision that it cites.
sig Difference {
  concepts: set Concept,
  class: one Class,
  disposition: one Disposition,
  ruling: lone Decision
}

-- Difference: whether the code cannot or should not follow the concept yet, or the concept
-- itself is wrong.
abstract sig Class {}
one sig CodeDefect, DefinitionDefect, Aspiration, IntendedGap extends Class {}

-- Difference: how long the difference may stay; `AcceptedUntil` is the disposition that the
-- records write `accepted`, which needs a date.
abstract sig Disposition {}
one sig Acknowledged, ToRemove, AcceptedUntil, Permanent extends Disposition {}

-- Difference: a defect of the definition cites a ruling or an open question, and only an
-- intended gap is permanent.
--@ four-loops/decision: P013-R1
fact Defects {
  all d: Difference | d.class = DefinitionDefect implies some d.ruling
  all d: Difference | d.disposition = Permanent implies d.class = IntendedGap
}
