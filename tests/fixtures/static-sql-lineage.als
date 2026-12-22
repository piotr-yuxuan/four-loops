-- The specification of static-sql-lineage's concepts, whole: the 18 files of Alloy of the
-- example store that was made of that project at its commit 69e1637, assembled into one
-- module by four-loops 0.1.0 on 22 December 2026, and kept to the letter below this comment.
-- It holds the speed and the verdicts of Alloy's checks: 41, at scope 3 confirmed at 5, all
-- passed. The lines `--@ four-loops/decision:` cite that project's own decisions.
module specification
sig Answer { edges: set Edge, gaps: set Gap, refusal: lone Refusal }

-- Answer, relates: every write has exactly one answer, and every answer is a write's.
fact OneAnswerPerWrite { all a: Answer | one answer.a }
fact GapAndRefusalOfOneAnswer { (all g: Gap | one gaps.g) and (all r: Refusal | one refusal.r) }

-- Answer, part refusal: nothing of a refused write is traced.
fact RefusalTracesNothing { all a: Answer | some a.refusal implies no a.edges and no a.gaps }

-- Answer and Catalog: a relation that the catalog does not know gives an
-- unknown_relation gap, and only such a relation does.
fact UnknownIsAGap {
  (all w: Write | no w.answer.refusal implies
    (all r: w.reads - w.pre.known | some g: w.answer.gaps | g.reason = UnknownRelation and g.about = r))
  (all w: Write, g: w.answer.gaps | g.reason = UnknownRelation implies g.about in w.reads - w.pre.known)
}

-- Catalog, means: an edge's parent is a column that the catalog knows when the write is
-- read; the columns that a query happens to read say nothing of a relation's columns.
fact EdgesFromKnownColumns {
  all w: Write, e: w.answer.edges | e.parent in e.parent.of.(w.pre.columns)
}

-- Answer, not: "no upstream" is said only of a column whose answer has no gap and no
-- refusal; unknown is not none.
fun noUpstream: set Column {
  {c: Column | some w: Write | c in w.outputs and no w.answer.gaps and no w.answer.refusal
     and no lineage.c}
}

---------------------------------------------------------------- Scenarios

-- answer.refusal-spreads (accept) and answer.stale-shape (reject).
assert RefusalSpreads {
  all w: Write | let v = w.nextWrite |
    (some v and w.mode = Replace and some w.answer.refusal and w.target in v.reads
      and no v.answer.refusal) implies
    (some g: v.answer.gaps | g.reason = UnknownRelation and g.about = w.target)
      and no v.answer.edges.parent.of & w.target
}

-- write.delete-own-condition (reject): a delete that reads only its target gives no edge.
--@ four-loops/decision: R13
assert DeleteOwnCondition {
  all w: Write | (w.statement = Delete and w.reads = w.target) implies no w.answer.edges
}

check RefusalSpreads for 5
check DeleteOwnCondition for 5
---------------------------------------------------------------- Derived terms

-- base relation: a relation that no write of the request has as its target.
fun base: set Relation { Relation - Write.target }

-- A consequence that does not hold: a base relation may be read by no write.
assert BaseIsRead { all r: base | some w: Write | r in w.reads }

-- write.delete-decides-rows (accept): such a world exists.
run DeleteDecidesRows {
  some w: Write | w.statement = Delete and some w.condition - w.target.~of
    and #w.target.(w.pre.columns) >= 2 and no w.answer.refusal
} for 5

-- write.contribute-keeps-columns (accept): an insert, then a view that reads both columns.
run ContributeThenRead {
  some w: Write | w.mode = Contribute and some w.nextWrite and w.target in w.nextWrite.reads
    and #w.target.(w.pre.columns) >= 2 and no (w + w.nextWrite).answer.refusal
} for 5
check BaseIsRead for 5 expect 1
---------------------------------------------------------------- Catalog

sig Catalog { known: set Relation, columns: Relation -> Column }

fact CatalogShape {
  (all k: Catalog | k.columns in k.known -> Column)
  (all k: Catalog, r: Relation | r.(k.columns).of in r)
}

-- Catalog, means: the catalog as it stands just before a write: as the request declares
-- it before the first write, and as the write before it leaves it otherwise.
fun pre[w: Write]: one Catalog { w = first => Request.declared else nextWrite.w.post }

-- Catalog, means: a replace write sets its target's columns to its outputs; a refused
-- one, or one whose star leaves its outputs unknown, makes its target unknown (P006-D7).
--@ four-loops/decision: P006-D7
fact ReplaceRecords {
  all w: Write | w.mode = Replace implies {
    (no w.answer.refusal and Wildcard not in w.answer.gaps.reason) implies
      (w.target in w.post.known and w.target.(w.post.columns) = w.outputs)
    (some w.answer.refusal or Wildcard in w.answer.gaps.reason) implies w.target not in w.post.known
  }
}

-- R12: a contribute write, refused or not, leaves its target as it was (P006-D7).
--@ four-loops/decision: R12, P006-D7
fact R12_ContributeKeepsTarget {
  all w: Write | w.mode = Contribute implies
    (w.target in w.post.known iff w.target in w.pre.known) and
    w.target.(w.post.columns) = w.target.(w.pre.columns)
}

-- Catalog, means: a write changes nothing of relations other than its target.
fact OthersUnchanged {
  all w: Write, r: Relation - w.target |
    (r in w.post.known iff r in w.pre.known) and r.(w.post.columns) = r.(w.pre.columns)
}

-- R15: a CREATE TABLE with a column list declares its relation and its columns to the
-- catalog of the commands; it is no write.
--@ four-loops/decision: R15
sig Declaration { declares: one Relation }

-- R15: the columns that a declaration declares are its relation's in the declared catalog.
--@ four-loops/decision: R15
fun with[d: Declaration]: set Column { d.declares.(Request.declared.columns) }

-- R15: a declared relation is in the declared catalog, with a column; no relation is
-- declared twice.
--@ four-loops/decision: R15
fact R15_Declarations {
  (all d: Declaration | d.declares in Request.declared.known and some d.with)
  (all disj d, e: Declaration | d.declares != e.declares)
}

-- answer.unknown-star (accept) and answer.silent-none (reject).
assert UnknownIsNotNone {
  all w: Write | (some w.reads - w.pre.known and no w.answer.refusal) implies some w.answer.gaps
}

-- catalog.unknown-relation (accept) and catalog.columns-guessed (reject).
assert NoColumnsGuessed { all w: Write, e: w.answer.edges | e.parent.of in w.pre.known }

-- write.contribute-keeps-columns and catalog.refused-contribute-keeps-target (accept).
--@ four-loops/decision: R12
assert ContributeKeepsColumns {
  all w: Write | w.mode = Contribute implies w.target.(w.post.columns) = w.target.(w.pre.columns)
}
check UnknownIsNotNone for 5
check NoColumnsGuessed for 5
check ContributeKeepsColumns for 5
sig Column { of: one Relation, cname: one Spelling }

-- Relation, part column: a column's name is read and normalised as a relation's is.
fact ColumnIdentity {
  all disj c, d: Column | c.of = d.of implies
    key[c.cname, Request.dialect] != key[d.cname, Request.dialect]
}
/*
 * The kernel of static-sql-lineage: docs/concepts.md at 69e1637 and the rulings of
 * docs/decisions.md that it states, moved into the concept store from the model of the
 * Alloy performance study (docs/work/research/alloy-performance/models/ssl.als).
 *
 * Kernel concepts are signatures, and their parts fields. A relation that the facts fix,
 * or that other fields determine, is a function, as is every derived term: neither holds
 * a fact of its own. Each fact names the entry or the ruling that states it, and a line
 * `--@ decision: <id>` names its decision record. Scenarios of docs/concepts.md become
 * assertions (what must follow) and runs (what must be possible) at the end. The model
 * abstracts SQL text: a write's query is what it reads, outputs and conditions on, not
 * its syntax.
 */

---------------------------------------------------------------- Dialect and names

-- Dialect: the rules for quoting and case under which every name of a request is read.
abstract sig Dialect {}
-- R3 and R17: the dialects of the build.
--@ four-loops/decision: R3, R17
one sig Snowflake, TSql, DuckDb, PostgreSql, Redshift, Databricks extends Dialect {}

-- Dialect, means: T-SQL, Redshift and Databricks ignore case, quoted or not (R14);
-- Snowflake, DuckDB and PostgreSQL fold an unquoted name and keep a quoted one exact.
--@ four-loops/decision: R14
fun key[s: Spelling, d: Dialect]: one Text {
  d in TSql + Redshift + Databricks => s.folded else (some s.quoted => s.exact else s.folded)
}
sig Edge { parent: one Column, child: one Column, kind: one Kind }

-- Edge, means: the child is one of the write's target columns, the parent a column of a
-- relation that the write reads.
fact EdgeEnds {
  all w: Write, e: w.answer.edges | e.child in w.outputs and e.parent.of in w.reads
}

-- Edge, means: a write gives at most one edge per pair of columns.
fact OneEdgePerPair {
  all a: Answer | all disj e, f: a.edges | e.parent != f.parent or e.child != f.child
}

-- Every edge is said by exactly one answer.
fact EdgeOfOneAnswer { all e: Edge | one edges.e }

-- R13: DELETE's condition and MERGE's ON give rows edges to every column of the target
-- from other relations' columns.
--@ four-loops/decision: R13
fact R13_ConditionReachesEveryColumn {
  all w: Write | w.statement in Delete + Merge and no w.answer.refusal implies
    all p: w.condition - w.target.~of, c: w.target.(w.pre.columns) |
      some e: w.answer.edges | e.parent = p and e.child = c
}

-- R13: a condition on the target's own row gives no edge; DELETE decides rows only.
--@ four-loops/decision: R13
fact R13_NoRowsFromOwnRow {
  (all w: Write, e: w.answer.edges | w.mode = Contribute and e.kind = Rows implies e.parent.of != w.target)
  (all w: Write | w.statement = Delete implies w.answer.edges.kind in Rows)
}
---------------------------------------------------------------- Answer

abstract sig GapReason {}
one sig Wildcard, UnknownRelation, UnresolvedReference, AmbiguousRelation, UnattributedUse,
  AnalysisFailed extends GapReason {}
sig Gap { reason: one GapReason, about: lone Relation }
-- graph: a write links its target to each relation that its query reads.
fun graph: Relation -> Relation { {t, r: Relation | some w: Write | w.target = t and r in w.reads} }
---------------------------------------------------------------- Edge

abstract sig Kind {}
one sig Copy, Derive, Rows extends Kind {}

-- Edge, part kind: when several kinds apply, the first of copy, derive, rows is kept.
fun earlier: Kind -> Kind { Copy -> (Derive + Rows) + Derive -> Rows }

-- R7: the catalogue of clauses and their kinds is carried over from the proof of
-- concept as tests, which are its home; a few of its rows, to show their shape.
--@ four-loops/decision: R7
abstract sig Clause {}
one sig Projection, Alias, Cast, Coalesce, Aggregate, WhereClause, JoinOn, GroupBy, Having,
  OrderUnderLimit extends Clause {}

-- R7: the kind that each of these clauses yields.
--@ four-loops/decision: R7
fun yields[c: Clause]: Kind {
  c in Projection + Alias => Copy else (c in Cast + Coalesce + Aggregate => Derive else Rows)
}
-- lineage: the edges of all the answers, a pair of columns once (R12: the union of the
-- writes' edges).
--@ four-loops/decision: R12
fun lineage: Column -> Column { {p, c: Column | some e: Answer.edges | e.parent = p and e.child = c} }

-- lineage, R12: where several writes give one pair, the first of copy, derive, rows.
--@ four-loops/decision: R12
fun lineageKind: Column -> Column -> Kind {
  {p, c: Column, k: Kind | some e: Answer.edges | e.parent = p and e.child = c and e.kind = k
     and no f: Answer.edges | f.parent = p and f.child = c and f.kind in earlier.k}
}

-- R12: the lineage gives one kind per pair of columns.
--@ four-loops/decision: R12
assert OneKindPerPair { all p, c: Column | lone lineageKind[p][c] }
check OneKindPerPair for 5
-- migration order's dependencies: a write after every write of each relation it reads.
fun dependsOn: Write -> Write { {w, v: Write | v.target in w.reads - w.target} }
---------------------------------------------------------------- Write

abstract sig Mode {}
one sig Replace, Contribute extends Mode {}

-- Write, part mode: CREATE ... AS, SELECT INTO and a bare query replace their target;
-- INSERT, UPDATE, DELETE and MERGE contribute to it. The statement fixes the mode (R13:
-- DELETE is a contribute write), and the mode what the write makes of the catalog
-- (P006-D7).
--@ four-loops/decision: R13, P006-D7
fun mode[w: Write]: Mode {
  w.statement in CreateView + CreateTableAs + SelectInto + BareQuery => Replace else Contribute
}
abstract sig RefusalReason {}
one sig NotOneStatement extends RefusalReason {}
-- P006-D1: a statement whose own target is not its write's is refused.
--@ four-loops/decision: P006-D1
one sig OtherTarget extends RefusalReason {}
one sig UnnamedOutput, DuplicateOutput, InvalidAgainstCatalog extends RefusalReason {}
sig Refusal { why: one RefusalReason }
-- A spelling is SQL text naming a relation or a column: its exact text, its text with
-- case folded, and whether it was quoted.
sig Text {}
one sig Quoted {}
sig Spelling { exact: one Text, folded: one Text, quoted: lone Quoted }

---------------------------------------------------------------- Relation and column

sig Relation { name: one Spelling }

-- Relation, identity: two spellings that normalise alike name one relation (R11: names
-- compare once completed by the request's defaults, a completion that the model leaves
-- out).
--@ four-loops/decision: R11
fact RelationIdentity {
  all disj r, s: Relation | key[r.name, Request.dialect] != key[s.name, Request.dialect]
}

-- dialect.tsql-ignores-case (accept) and dialect.tsql-delimited-as-exact (reject).
--@ four-loops/decision: R14
assert TSqlIgnoresCase {
  Request.dialect = TSql implies all disj r, s: Relation | r.name.folded != s.name.folded
}
check TSqlIgnoresCase for 5
-- One request: one dialect and the catalog that it declares. Its writes follow one
-- another from the first (fact Order).
one sig Request {
  dialect: one Dialect,
  declared: one Catalog
}

-- The request's first write: the one that no write precedes.
fun first: lone Write { Write - Write.nextWrite }

-- Catalog, means: the writes are read in the request's order, one after another from the
-- first, each against the catalog as it stands just before it.
fact Order {
  lone first
  Write = first.*nextWrite
  (no w: Write | w in w.^nextWrite)
}
-- trace and uses: a column's edges upstream and downstream, through earlier writes.
fun trace: Column -> Column { ^(~lineage) }
fun uses: Column -> Column { ^lineage }
abstract sig Statement {}
-- R2: any write, not views alone.
--@ four-loops/decision: R2
one sig CreateView, CreateTableAs, SelectInto, BareQuery, Insert, Update, Delete, Merge
  extends Statement {}

sig Write {
  target: one Relation,
  statement: one Statement,
  reads: some Relation,      -- Write, not: a statement that reads no relation is no write
  outputs: set Column,       -- the target's columns that the write defines or reaches
  condition: set Column,     -- what DELETE's condition or MERGE's ON reads (R13)
  nextWrite: lone Write,     -- the request's order
  post: one Catalog,         -- the catalog as it stands just after the write
  answer: one Answer
}

-- Write, part mode: a write's outputs are columns of its target.
fact OutputsOfTarget { all w: Write | w.outputs.of in w.target }

-- R13: only DELETE and MERGE have a matching condition, over relations that they read.
--@ four-loops/decision: R13
fact Conditions {
  (all w: Write | some w.condition implies w.statement in Delete + Merge)
  (all w: Write | w.condition.of in w.reads)
}

-- R13: DELETE is a contribute write that reaches every column of its target.
--@ four-loops/decision: R13
fact DeleteReachesAll {
  all w: Write | w.statement = Delete implies w.outputs = w.target.(w.pre.columns)
}
