-- Home: a concept's binding to the code, with the names of the types that belong to it and
-- the files that it claims.
sig Binding {
  concept: one Concept,
  home: set Name,
  paths: set File
}

-- Home: a type of the code, with its name and the file that defines it.
sig Type {
  name: one Name,
  file: one File
}

-- Home: a file of the code, with the nearest store that covers it.
sig File {
  store: one Store
}

-- Home: a concept has at most one binding.
--@ four-loops/decision: P013-R1
fact OneBindingPerConcept {
  all c: Concept | lone concept.c
}
