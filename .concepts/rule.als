-- Rule: a rule that the code's names follow.
abstract sig Rule {}
one sig Homeless, DefinedTwice, Retired, Rejected extends Rule {}

-- Rule: the types that break each rule, a file being judged by its nearest store and the
-- stores above it:
-- - homeless: no home of the file's stores names the type;
-- - defined twice: another type carries its name, in a file whose nearest store lies on one
--   path with its own, or that a home of a store above both files names;
-- - retired: its name holds every word of a name that a ruling retired;
-- - rejected: its name holds a word that a concept claiming its file rejects outright.
fun breaks: Rule -> Type {
  Homeless -> { t: Type | t.name not in { b: Binding | b.concept.store in t.file.store.*above }.home }
  + DefinedTwice -> { t: Type | some u: Type - t | u.name = t.name and (
      u.file.store in t.file.store.*above or t.file.store in u.file.store.*above
      or t.name in { b: Binding | b.concept.store in t.file.store.*above & u.file.store.*above }.home) }
  + Retired -> { t: Type | some r: retiredNames | r.words in t.name.words }
  + Rejected -> { t: Type | some t.name.words & paths.(t.file).concept.rejects }
}
