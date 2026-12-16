module kernel

open util/ordering[Step] as order

/*
 * A small kernel of lineage: relations, their columns, edges and their kinds. A line
 * `--@ decision: <id>` names the ruling that a fact states.
 */

---------------------------------------------------------------- Relation and column

-- Relation: a named set of rows.
sig Relation {}

-- Column: a part of a relation.
sig Column { of: one Relation }

--@ decision: R1
fact ColumnsOfRelations { all r: Relation | some of.r }

---------------------------------------------------------------- Edges

-- Kind: how a column reaches another.
abstract sig Kind {}
one sig Copy, Derive extends Kind {}

-- A step of a write, ordered.
--@ aux
sig Step {}

-- Edge: a column that reaches another.
sig Edge { parent: one Column, child: one Column, kind: one Kind }

--@ decision: R1
fact EdgeEnds { all e: Edge | e.parent != e.child }

-- Two concepts at once: placed with the nearest that it references.
fact EdgesAcrossRelations { all e: Edge | e.parent.of != e.child.of or e.kind = Derive }

assert NoLoop { no e: Edge | e.parent = e.child }
check NoLoop for 3

run Lineage { some Edge } for 3
