//! The Alloy checks, each on a specification that plants the defect it must find, as the plan
//! of the first version lists them (decision 4): a contradiction, a vacuous concept, a term
//! defined twice, a derivable field beside a free one, a subset signature that a fact fixes,
//! a failing assertion; a sound specification passes, and a failure that a larger scope
//! refutes is not reported. Expectations come from the meaning of each specification. The
//! cache of their results is held to its criteria in the plan and in `docs/reference/checks.md`:
//! it serves only an unchanged specification under unchanged settings, and a cached check
//! still finds tampering. `freeze` asks the same of a store: a check that passes, entries and
//! undecided commands included.

mod common;

use common::Project;

/// A project whose store holds one specification, its settings given, not yet adopted: the
/// check then reports integrity errors too, which these tests leave aside.
fn store(spec: &str, settings: &str) -> Project {
    common::alloy();
    let project = Project::new();
    project.ok(&["init", "--locale", "en-GB"]);
    project.write(".concepts/concepts.als", spec);
    project.write(".concepts/four-loops.toml", settings);
    project
}

const SETTINGS: &str = "locale = \"en-GB\"\n[spec]\nscope = 3\nconfirm_scope = 5\n";

/// The lines of `four-loops check` that report the Alloy checks: an area that names a check.
fn verdicts(project: &Project, extra: &[&str]) -> Vec<String> {
    let mut args = vec!["check"];
    args.extend(extra);
    let run = project.run(&args, "");
    assert!(run.code() == 0 || run.code() == 1, "check failed to run:\n{}\n{}", run.stdout(), run.stderr());
    let checks = ["consistent", "not vacuous", "distinct", "independent", "asserted", "specification"];
    run.stdout()
        .lines()
        .filter(|line| checks.iter().any(|check| line.starts_with(&format!("error: {check}:"))))
        .map(str::to_owned)
        .collect()
}

#[test]
fn a_sound_specification_passes_every_check() {
    let project = store(
        "sig Relation { columns: set Column }\nsig Column {}\n\
         fact OneHome { all c: Column | lone columns.c }\n\
         fun base: set Relation { Relation - columns.Column.~columns }\n\
         assert Homes { all c: Column | lone columns.c }\ncheck Homes for 3\n",
        SETTINGS,
    );
    assert_eq!(verdicts(&project, &[]), Vec::<String>::new());
}

#[test]
fn a_contradiction_is_found_and_its_facts_named() {
    let project = store("sig A {}\nfact Some { some A }\nfact None { no A }\n", SETTINGS);
    let found = verdicts(&project, &[]);
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(
        found[0].starts_with("error: consistent: the specification: no instance satisfies every fact"),
        "{found:#?}"
    );
    assert!(found[0].contains("some A") && found[0].contains("no A"), "the core names both facts: {found:#?}");
}

#[test]
fn a_vacuous_concept_is_named() {
    let project = store("sig A {}\nsig B { f: set A }\nfact { no B }\n", SETTINGS);
    let found = verdicts(&project, &[]);
    assert!(
        found.iter().any(|line| line.starts_with("error: not vacuous: B: no instance has it non-empty, up to scope 5"))
    );
    assert!(found.iter().any(|line| line.starts_with("error: not vacuous: B.f:")));
    assert!(!found.iter().any(|line| line.starts_with("error: not vacuous: A:")), "{found:#?}");
}

#[test]
fn a_concept_that_needs_more_atoms_than_the_scope_is_not_vacuous() {
    let spec = "sig A {}\nsig B { s: set A }\nfact { all b: B | #b.s = 4 }\n";
    let found = verdicts(&store(spec, SETTINGS), &[]);
    assert!(!found.iter().any(|line| line.contains("not vacuous")), "scope 5 refutes the failure at 3: {found:#?}");
}

#[test]
fn a_term_defined_twice_is_found_and_only_it() {
    let spec = "sig A { f, g: set A }\n\
                fun reach: A -> A { ^f }\nfun reachAgain: A -> A { f + f.^f }\n";
    let found = verdicts(&store(spec, SETTINGS), &[]);
    let distinct: Vec<&String> = found.iter().filter(|line| line.starts_with("error: distinct:")).collect();
    assert_eq!(distinct.len(), 1, "{found:#?}");
    assert!(
        distinct[0].starts_with("error: distinct: reach and reachAgain: no instance tells them apart"),
        "{found:#?}"
    );
}

#[test]
fn a_derivable_field_is_found_beside_a_free_one() {
    let spec = "sig B {}\nsig A { f, g, h: set B }\nfact Same { all a: A | a.g = a.f }\n";
    let found = verdicts(&store(spec, SETTINGS), &[]);
    let derivable: Vec<&String> = found.iter().filter(|line| line.starts_with("error: independent:")).collect();
    assert_eq!(derivable.len(), 2, "f and g each fix the other: {found:#?}");
    assert!(derivable.iter().any(|line| line.starts_with("error: independent: A.f: fixed by the other concepts")));
    assert!(derivable.iter().any(|line| line.starts_with("error: independent: A.g: fixed by the other concepts")));
}

#[test]
fn a_subset_signature_that_a_fact_fixes_is_derivable() {
    let spec = "sig C {}\nsig B { r: set C }\nsig A in B {}\nfact Defined { A = r.C }\n";
    let found = verdicts(&store(spec, SETTINGS), &[]);
    assert!(
        found.iter().any(|line| line.starts_with("error: independent: A: fixed by the other concepts")),
        "{found:#?}"
    );
    assert!(!found.iter().any(|line| line.starts_with("error: independent: B.r")), "{found:#?}");
}

#[test]
fn a_failing_assertion_shows_its_counterexample_and_expect_turns_it_round() {
    let spec = "sig A { f: set A }\nassert Symmetric { f = ~f }\n";
    let failing = store(&format!("{spec}check Symmetric for 3\n"), SETTINGS);
    let found = verdicts(&failing, &[]);
    assert!(
        found.iter().any(|line| line.starts_with("error: asserted: Symmetric: a counterexample exists: ")),
        "{found:#?}"
    );
    let expected = store(&format!("{spec}check Symmetric for 3 expect 1\n"), SETTINGS);
    assert!(!verdicts(&expected, &[]).iter().any(|line| line.contains("asserted")));
}

#[test]
fn a_temporal_module_gets_consistency_and_assertions_only() {
    let spec = "sig Node {}\nvar sig Active in Node {}\nfact Grow { always Active in Active' }\n\
                assert Kept { always all n: Active | after n in Active }\ncheck Kept for 3 but 4 steps\n";
    let project = store(spec, SETTINGS);
    assert_eq!(verdicts(&project, &[]), Vec::<String>::new());
    let report = project.run(&["check"], "").stdout();
    assert!(report.contains("alloy: 5 of 5 checks passed"), "consistent, three not applicable, Kept:\n{report}");
}

#[test]
fn shortcuts_change_the_runs_and_not_the_verdicts() {
    let spec = "sig B {}\nsig A { f, g, h: set B }\nfact Same { all a: A | a.g = a.f }\n\
                fun all1: A -> B { f + h }\nfun all2: A -> B { h + g }\n";
    let shortcuts = verdicts(&store(spec, SETTINGS), &[]);
    let alone = verdicts(&store(spec, &format!("{SETTINGS}shortcuts = false\n")), &[]);
    assert!(shortcuts.iter().any(|line| line.starts_with("error: distinct: all1 and all2")), "{shortcuts:#?}");
    assert_eq!(shortcuts, alone);
}

#[test]
fn symbolic_bounds_give_the_same_outcomes_with_more_clauses() {
    let spec = "sig B {}\nsig A { f, g: set B, next: lone A }\nsig C in A {}\n\
                fact { all a: A | a.g in a.f and a not in a.^next }\nfun firsts: set A { A - A.next }\n\
                assert Acyclic { no a: A | a in a.^next }\ncheck Acyclic for 3\n";
    let off = store(spec, SETTINGS);
    let on = store(spec, &format!("{SETTINGS}[alloy]\nsymbolic_bounds = true\n"));
    assert_eq!(verdicts(&off, &[]), verdicts(&on, &[]));
    let clauses = |project: &Project| -> u64 {
        let text = project.run(&["check"], "").stdout();
        let line = text.lines().find(|line| line.starts_with("runs:")).unwrap_or_default().to_owned();
        line.split("; ").find_map(|part| part.strip_suffix(" clauses")).and_then(|n| n.parse().ok()).unwrap_or(0)
    };
    let (fewer, more) = (clauses(&off), clauses(&on));
    assert!(fewer > 0 && fewer < more, "clauses without symbolic bounds {fewer}, with {more}");
}

#[test]
fn a_fact_of_the_first_state_does_not_fix_a_variable_relation_for_good() {
    // The counterexample of the sibling study's verification: with symbolic bounds off and
    // partial-instance inference on, `Pending = Msg` would fix Pending in every state.
    let spec = "abstract sig Msg {}\none sig M1, M2 extends Msg {}\nvar sig Pending in Msg {}\n\
                fact init { Pending = Msg }\nrun Drains { eventually no Pending } for 3\n\
                assert Stays { always some Pending }\ncheck Stays for 3\n";
    let found = verdicts(&store(spec, SETTINGS), &[]);
    assert!(!found.iter().any(|line| line.contains("asserted: Drains")), "the run has an instance: {found:#?}");
    assert!(found.iter().any(|line| line.starts_with("error: asserted: Stays: a counterexample exists")), "{found:#?}");
}

#[test]
fn shortcuts_keep_separating_until_no_instance_can() {
    // Each field contains the next: telling them all apart takes several instances, which
    // the joint search must keep finding rather than stop after its first.
    let spec = "sig B {}\nsig A { a, b, c, d, e, f: set B }\n\
                fact { all x: A | x.a in x.b and x.b in x.c and x.c in x.d and x.d in x.e and x.e in x.f }\n";
    let shortcuts = store(spec, SETTINGS);
    let alone = store(spec, &format!("{SETTINGS}shortcuts = false\n"));
    assert_eq!(verdicts(&shortcuts, &[]), Vec::<String>::new());
    assert_eq!(verdicts(&alone, &[]), Vec::<String>::new());
    let runs = |project: &Project| -> u32 {
        let text = project.run(&["check"], "").stdout();
        let line = text.lines().find(|line| line.starts_with("runs:")).unwrap_or_default().to_owned();
        line.trim_start_matches("runs: ")
            .split("; ")
            .next()
            .unwrap_or("")
            .split(", ")
            .filter_map(|p| p.rsplit(' ').next()?.parse::<u32>().ok())
            .sum()
    };
    assert!(runs(&shortcuts) < runs(&alone), "shortcuts save runs");
}

#[test]
fn a_command_past_its_deadline_is_undecided_and_never_cached() {
    let spec = "sig A { r: set A }\n\
                run Heavy { some a: A | a not in a.^r and #A = 40 and all b: A | some b.r } for 80 but 7 int\n";
    let project = store(spec, &format!("{SETTINGS}[alloy]\ntimeout = 1\n"));
    for _ in 0..2 {
        let run = project.run(&["check"], "");
        assert_eq!(run.code(), 3, "{}", run.stdout());
        let output = run.stdout();
        // `Heavy` passes the deadline; on a loaded machine the first command, which warms the
        // JVM up, may pass it first, and a consistency check that does stops the others.
        let undecided = |line: &str| line.ends_with(": undecided: a command passed its deadline of 1 s");
        assert!(output.lines().any(|line| line.starts_with("error: ") && undecided(line)), "{output}");
        assert!(
            output.lines().any(|line| line.starts_with("alloy:") && line.ends_with(", ran")),
            "not from the cache:\n{output}"
        );
    }
}

#[test]
fn a_subset_signature_whose_name_starts_like_the_keyword_is_still_checked() {
    let spec = "sig B {}\nsig signal in B {}\nsig sigma in B {}\n";
    let found = verdicts(&store(spec, SETTINGS), &[]);
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn facts_that_need_more_atoms_than_the_scope_are_not_a_contradiction() {
    let found = verdicts(&store("sig A {}\nfact Four { #A = 4 }\n", SETTINGS), &[]);
    assert!(!found.iter().any(|line| line.contains("consistent")), "scope 5 holds four atoms: {found:#?}");
}

#[test]
fn a_consistency_check_whose_confirming_run_passes_its_deadline_is_undecided() {
    // The facts need four atoms, so scope 3 holds no instance; scope 80 holds one, but the
    // closure over 80 atoms takes far longer than the second that the deadline gives.
    let spec = "sig A { r: set A }\n\
                fact Chain { some disj a, b, c, d: A | b in a.r and c in b.r and d in c.r and a not in a.^r }\n\
                fact Total { all x: A | some x.r }\n";
    let settings = "locale = \"en-GB\"\n[spec]\nscope = 3\nconfirm_scope = 80\n\n[alloy]\ntimeout = 1\n";
    let project = store(spec, settings);
    let run = project.run(&["check"], "");
    let output = run.stdout();
    assert_eq!(run.code(), 3, "{output}");
    assert!(output.contains("error: consistent: the specification: undecided"), "{output}");
    assert!(!output.contains("no instance satisfies every fact"), "scope 80 was never decided:\n{output}");
}

/// Whether the store's lock says it is open.
fn open(project: &Project) -> bool {
    project.read(".concepts/concepts.lock").lines().any(|line| line == "state = \"open\"")
}

/// A store is frozen only when it passes its check (`docs/reference/commands.md`): an entry
/// that a change to the specification left out of step, which a frozen store could not
/// redraft, keeps it open.
#[test]
fn an_entry_out_of_step_keeps_the_store_open() {
    let project = store("sig Book {}\n", SETTINGS);
    let entry = "+++\nconcept = \"Book\"\ntier = \"kernel\"\nalloy = [\"Book\"]\n+++\n\n# Book\n\nA book.\n";
    project.write(".concepts/book.en-GB.md", entry);
    project.ok(&["decision", "new", "--id", "R1", "--title", "A book is a concept"]);
    project.ok(&["adopt", "--decision", "R1"]);
    let changed = "sig Book { next: lone Book }\n";
    let write = project.run(&["write", "concepts.als", "--decision", "R1"], changed);
    assert_eq!(write.code(), 0, "{}", write.stderr());
    let run = project.run(&["freeze"], "");
    assert_eq!(run.code(), 1, "{}{}", run.stdout(), run.stderr());
    assert!(run.stderr().contains("book.en-GB.md is out of step"), "{}", run.stderr());
    assert!(open(&project));
}

/// Undecided is no pass (`docs/reference/commands.md`, status 3), so a store whose check is
/// undecided is not frozen: here the specification passes at a confirming scope of 5, then the
/// settings ask for 80 within a second. Its own command, at the four atoms that its facts
/// need, replaces Alloy's default one, which would find no instance at scope 3.
#[test]
fn a_store_whose_check_is_undecided_cannot_be_frozen() {
    let spec = "--@ aux\nsig A { r: set A }\n\
                fact Chain { some disj a, b, c, d: A | b in a.r and c in b.r and d in c.r and a not in a.^r }\n\
                fact Total { all x: A | some x.r }\nrun Chain {} for 4\n";
    let project = store(spec, SETTINGS);
    project.ok(&["decision", "new", "--id", "R1", "--title", "A chain of four"]);
    project.ok(&["adopt", "--decision", "R1"]);
    assert_eq!(project.accept("R1", "Yes.").code(), 0);
    let check = project.run(&["check"], "");
    assert_eq!(check.code(), 0, "the store passes first:\n{}", check.stdout());
    let settings = "locale = \"en-GB\"\n[spec]\nscope = 3\nconfirm_scope = 80\n\n[alloy]\ntimeout = 1\n";
    project.write(".concepts/four-loops.toml", settings);
    project.ok(&["adopt", "four-loops.toml"]);
    let run = project.run(&["freeze"], "");
    assert_eq!(run.code(), 1, "{}{}", run.stdout(), run.stderr());
    assert!(run.stderr().contains("undecided"), "{}", run.stderr());
    assert!(open(&project));
}

/// The output of `four-loops check`, and its summary line of the Alloy checks.
fn check(project: &Project) -> (String, String) {
    let output = project.run(&["check"], "").stdout();
    let summary = output.lines().find(|line| line.starts_with("alloy:")).unwrap_or_default().to_owned();
    (output, summary)
}

#[test]
fn an_adoption_that_cannot_stamp_every_entry_stamps_none() {
    let project = store("sig Relation {}\nsig View {}\n", SETTINGS);
    project.ok(&["decision", "new", "--id", "R1", "--title", "The kernel"]);
    project.ok(&["adopt", "--decision", "R1"]);
    let relation =
        "+++\nconcept = \"Relation\"\ntier = \"kernel\"\nalloy = [\"Relation\"]\n+++\n\n# Relation\n\nRows.\n";
    // It translates a declaration that the specification lacks, so no fragment stamps it.
    let view = "+++\nconcept = \"View\"\ntier = \"kernel\"\nalloy = [\"Nothing\"]\n+++\n\n# View\n\nA query.\n";
    project.write(".concepts/relation.en-GB.md", relation);
    project.write(".concepts/view.en-GB.md", view);
    let run = project.run(&["adopt", "relation.en-GB.md", "view.en-GB.md"], "");
    assert_ne!(run.code(), 0, "{}", run.stdout());
    assert_eq!(project.read(".concepts/relation.en-GB.md"), relation, "stamped alone:\n{}", run.stderr());
}

#[test]
fn tampering_is_found_after_a_cached_check_and_a_changed_setting_misses_the_cache() {
    let project = store("sig A { f: set A }\n", SETTINGS);
    let (output, summary) = check(&project);
    assert!(summary.ends_with(", ran"), "{output}");
    let (output, summary) = check(&project);
    assert!(summary.ends_with(", cached"), "an unchanged store starts no JVM:\n{output}");
    project.write(".concepts/README.md", "# Concepts\n\nEdited by hand.\n");
    let (output, summary) = check(&project);
    assert!(
        output.lines().any(|line| line.starts_with("error: integrity: README.md was edited outside four-loops")),
        "{output}"
    );
    assert!(summary.ends_with(", cached"), "the specification did not change:\n{output}");
    project.write(".concepts/four-loops.toml", &SETTINGS.replace("scope = 3", "scope = 4"));
    let (output, summary) = check(&project);
    assert!(summary.ends_with(", ran"), "{output}");
}

/// The lines of `four-loops check` of one area and level, such as `error: decisions`.
fn lines(project: &Project, prefix: &str) -> Vec<String> {
    let output = project.run(&["check"], "").stdout();
    output.lines().filter(|line| line.starts_with(&format!("{prefix}: "))).map(str::to_owned).collect()
}

#[test]
fn a_namespaced_decision_must_exist() {
    let project = store("--@ four-loops/aux\nsig A {}\n--@ four-loops/decision: R9\nfact F { some A }\n", SETTINGS);
    let cited = lines(&project, "error: decisions");
    assert!(cited.iter().any(|line| line.ends_with("concepts.als:4 cites R9, which no record holds")), "{cited:?}");
    project.ok(&["decision", "new", "--id", "R9", "--title", "A exists"]);
    let cited = lines(&project, "error: decisions");
    assert!(!cited.iter().any(|line| line.contains("R9")), "{cited:?}");
}

#[test]
fn a_namespaced_aux_needs_no_entry() {
    let project = store("--@ four-loops/aux\nsig A {}\nsig B {}\n", SETTINGS);
    let untranslated = lines(&project, "error: translations");
    assert!(untranslated.iter().any(|line| line.contains("B has no entry")), "{untranslated:?}");
    assert!(!untranslated.iter().any(|line| line.contains("A has no")), "{untranslated:?}");
}

#[test]
fn a_short_form_still_checks_and_warns_once_per_file() {
    // The atoms of an enumeration share their line, and the annotation above it counts once.
    let spec = "--@ aux\nsig A {}\n--@ decision: R1\nfact F { some A }\n--@ decision: R1\nfact G { lone A }\n\
                --@ aux\nabstract sig K {}\n--@ aux\none sig K1, K2 extends K {}\n";
    let project = store(spec, SETTINGS);
    project.ok(&["decision", "new", "--id", "R1", "--title", "One A"]);
    project.ok(&["adopt", "--decision", "R1"]);
    assert_eq!(project.accept("R1", "Yes.").code(), 0);
    let run = project.run(&["check"], "");
    assert_eq!(run.code(), 0, "the short forms still check:\n{}\n{}", run.stdout(), run.stderr());
    let output = run.stdout();
    let warned: Vec<&str> = output.lines().filter(|line| line.starts_with("warning: annotations: ")).collect();
    let [warning] = warned.as_slice() else { panic!("one warning for the file: {warned:?}") };
    assert!(warning.contains("concepts.als: "), "{warning}");
    assert!(warning.contains("(5)"), "{warning}");
    assert!(warning.contains("`--@ four-loops/decision:`") && warning.contains("`--@ four-loops/aux`"), "{warning}");
}

#[test]
fn an_unknown_name_in_the_namespace_is_an_error() {
    let spec = "--@ four-loops/decisoin: R1\n--@ other/thing\n--@ note: x\n--@ four-loops/aux\nsig A {}\n";
    let project = store(spec, SETTINGS);
    let unknown = lines(&project, "error: annotations");
    let [error] = unknown.as_slice() else { panic!("one error, for the name in the namespace: {unknown:?}") };
    assert!(error.contains("concepts.als:5: "), "{error}");
    assert!(error.contains("`four-loops/decisoin`") && error.contains("`four-loops/decision`"), "{error}");
    assert!(lines(&project, "warning: annotations").is_empty(), "no short form here");
}

/// An entry of a concept, translating one declaration, with its summary.
fn entry(concept: &str, alloy: &str, summary: &str) -> String {
    format!("+++\nconcept = \"{concept}\"\ntier = \"kernel\"\nalloy = [\"{alloy}\"]\n+++\n\n# {concept}\n\n{summary}\n")
}

#[test]
fn a_store_in_pairs_passes_every_check() {
    let project = store("-- Relation.\nsig Relation {}\n", SETTINGS);
    project.write(".concepts/relation.en-GB.md", &entry("Relation", "Relation", "A named set of rows."));
    project.write(
        ".concepts/column.als",
        "sig Column { of: one Relation }\n\nfact Owned { all r: Relation | some of.r }\n",
    );
    project.write(".concepts/column.en-GB.md", &entry("Column", "Column", "A part of a relation (`Owned`)."));
    project.ok(&["decision", "new", "--id", "R1", "--title", "Columns belong to relations"]);
    project.ok(&["adopt", "--decision", "R1"]);
    assert_eq!(project.accept("R1", "Yes.").code(), 0);
    let run = project.run(&["check"], "");
    let output = run.stdout();
    assert_eq!(run.code(), 0, "{output}\n{}", run.stderr());
    assert!(output.lines().any(|line| line.starts_with("alloy: ") && line.contains(" checks passed")), "{output}");
    assert!(output.contains("passed: the store is open"), "{output}");
}

#[test]
fn an_entry_in_another_locale_is_an_error() {
    let project = store("--@ four-loops/aux\nsig Relation {}\n", SETTINGS);
    project.write(".concepts/relation.fr-FR.md", &entry("Relation", "Relation", "Un ensemble nommé de lignes."));
    let foreign = lines(&project, "error: translations");
    assert!(
        foreign.iter().any(|line| line.contains("relation.fr-FR.md is in another locale than the store's, `en-GB`")),
        "{foreign:?}"
    );
}

#[test]
fn an_untranslated_concept_is_told_where_its_entry_goes() {
    let project = store("sig Relation {}\n", SETTINGS);
    project.write(".concepts/book.als", "-- Book.\nsig Book {}\n");
    let untranslated = lines(&project, "error: translations");
    let told = "Book has no entry: write `book.en-GB.md` beside `book.als`, or mark it `--@ four-loops/aux`";
    assert!(untranslated.iter().any(|line| line.ends_with(told)), "{untranslated:?}");
    assert!(untranslated.iter().all(|line| !line.contains("en/")), "{untranslated:?}");
    // An entry already beside it is not to be written again.
    project.write(".concepts/book.als", "-- Book.\nsig Book {}\nsig Page {}\n");
    let book = "+++\nconcept = \"Book\"\ntier = \"kernel\"\nalloy = [\"Book\"]\n+++\n\n# Book\n\nA book.\n";
    project.write(".concepts/book.en-GB.md", book);
    let untranslated = lines(&project, "error: translations");
    let told = "Page has no entry: add it to `alloy` in `book.en-GB.md`, if it serves that concept, \
                or mark it `--@ four-loops/aux`";
    assert!(untranslated.iter().any(|line| line.ends_with(told)), "{untranslated:?}");
}

#[test]
fn an_assembled_error_names_the_file_as_written() {
    let project = store("sig A {}\n", SETTINGS);
    project.write(".concepts/b.als", "-- B.\nsig B { f: one Nope }\n");
    let errors = lines(&project, "error: specification");
    assert!(errors.iter().any(|line| line.contains("b.als:2:") && line.contains("Nope")), "{errors:?}");
    assert!(errors.iter().all(|line| !line.contains("specification.als")), "{errors:?}");
    // An unsat core names its facts where they were written, in two files.
    project.write(".concepts/b.als", "-- B.\nfact Some { some A }\n");
    project.write(".concepts/c.als", "\n\nfact None { no A }\n");
    let found = verdicts(&project, &[]);
    let [contradiction] = found.as_slice() else { panic!("one contradiction: {found:#?}") };
    assert!(contradiction.contains("b.als:2") && contradiction.contains("c.als:3"), "{contradiction}");
    assert!(!contradiction.contains("specification.als"), "{contradiction}");
}

#[test]
fn an_entry_whose_declarations_sit_elsewhere_is_advised() {
    let project = store("sig Relation { name: one Text }\n", SETTINGS);
    project.write(".concepts/text.als", "sig Text {}\n");
    let both = "+++\nconcept = \"Relation\"\ntier = \"kernel\"\nalloy = [\"Relation\", \"Text\"]\n+++\n\n# Relation\n\nRows.\n";
    project.write(".concepts/concepts.en-GB.md", both);
    let advised = lines(&project, "warning: translations");
    let [warning] = advised.as_slice() else { panic!("one warning, for Text: {advised:?}") };
    assert!(warning.ends_with("concepts.en-GB.md translates Text, which text.als declares: move it beside its entry"));
    let errors = lines(&project, "error: translations");
    assert!(errors.iter().all(|line| !line.contains("text.als")), "advice, not an error: {errors:?}");
}

#[test]
fn a_file_without_entry_and_an_entry_without_file_are_silent() {
    let project = store("sig Relation { columns: set Relation }\n", SETTINGS);
    project.write(".concepts/concepts.en-GB.md", &entry("Relation", "Relation", "Rows."));
    // Facts with no entry; a provisional entry with no file; an entry of another file's field.
    project.write(".concepts/rules.als", "fact NoLoop { no r: Relation | r in r.columns }\n");
    project.write(".concepts/lineage.en-GB.md", "+++\nconcept = \"lineage\"\ntier = \"context\"\n+++\n\nEdges.\n");
    project.write(".concepts/columns.en-GB.md", &entry("columns", "Relation.columns", "A relation's columns."));
    assert_eq!(lines(&project, "warning: translations"), Vec::<String>::new());
}

/// A project whose root store holds one specification and whose domains' stores hold the
/// files given, by path from the project's root, none adopted: the check reports their
/// integrity too, which these tests leave aside.
fn domains(root: &str, files: &[(&str, &str)]) -> Project {
    let project = store(root, SETTINGS);
    for (path, text) in files {
        project.write(path, text);
    }
    project
}

/// The lines of a check's output that start with a prefix.
fn starting<'a>(output: &'a str, prefix: &str) -> Vec<&'a str> {
    output.lines().filter(|line| line.starts_with(prefix)).collect()
}

const RELATION: &str = "sig Relation {}\nassert Same { all r: Relation | r = r }\ncheck Same for 3\n";
const ENGINE: &str = "src/engine/.concepts/plan.als";
const ANSWER: &str = "src/answer/.concepts/answer.als";
/// A file of ties at the root, which ties the engine and the answer.
const TIES: &str = ".concepts/ties.als";

/// A domain's store is checked in an assembly of its own, with the root's files, whose commands
/// it runs again; its facts can make a root's signature vacuous, which the root's assembly alone
/// does not show. Each assembly has its summary line, named.
#[test]
fn a_domain_is_checked_with_the_root() {
    let plan = "sig Plan { reads: set Relation }\nfact Empty { no Relation }\n";
    let project = domains(RELATION, &[(ENGINE, plan)]);
    let output = project.run(&["check"], "").stdout();
    let vacuous = starting(&output, "error: not vacuous: Relation: ");
    let [vacuous] = vacuous.as_slice() else { panic!("one line for Relation: {output}") };
    assert!(vacuous.ends_with(" (in src/engine)"), "{output}");
    assert!(starting(&output, "error: specification:").is_empty(), "the engine names the root's Relation: {output}");
    let summaries = starting(&output, "alloy: ");
    assert!(
        summaries[0].starts_with("alloy: the root: ") && summaries[1].starts_with("alloy: src/engine: "),
        "{output}"
    );
    let runs: Vec<&str> = output.lines().skip_while(|line| !line.starts_with("alloy: src/engine: ")).collect();
    assert!(runs[1].starts_with("runs: asserted 1,"), "the root's check runs again: {output}");
}

/// An assertion of the root that holds with the root's files alone may fail with a domain's:
/// a signature that extends one of the root's adds atoms that it never counted, so the domain's
/// assembly runs the root's commands again.
#[test]
fn a_root_assertion_is_checked_again_with_a_domain_that_extends_its_signature() {
    let root = "abstract sig Edge {}\nsig Copy, Derive extends Edge {}\n\
                assert TwoKinds { Edge = Copy + Derive }\ncheck TwoKinds for 3\n";
    let output = domains(root, &[(ENGINE, "sig Rows extends Edge {}\n")]).run(&["check"], "").stdout();
    let failed = starting(&output, "error: asserted: TwoKinds: a counterexample exists");
    let [failed] = failed.as_slice() else { panic!("one line for TwoKinds: {output}") };
    assert!(failed.ends_with(" (in src/engine)"), "the root's assembly alone holds it: {output}");
}

/// A file of ties at the root is checked in the assembly of each domain it ties, with the
/// other's files, and never in the root's alone, which holds neither.
#[test]
fn a_tie_is_checked_with_both_domains_and_never_with_the_root_alone() {
    let ties = "--@ four-loops/domains: src/engine, src/answer\nassert Never { no Plan }\ncheck Never for 3\n";
    let project = domains(RELATION, &[(ENGINE, "sig Plan {}\n"), (ANSWER, "sig Answer {}\n"), (TIES, ties)]);
    let output = project.run(&["check"], "").stdout();
    assert!(starting(&output, "error: specification:").is_empty(), "the root's assembly holds no tie: {output}");
    let never = starting(&output, "error: asserted: Never: a counterexample exists");
    let [never] = never.as_slice() else { panic!("one line for Never: {output}") };
    assert!(never.ends_with(" (in src/answer, src/engine)"), "{output}");
}

/// A nested domain's assembly takes the files of ties that name one of its stores.
#[test]
fn a_nested_domain_takes_the_ties_of_its_stores() {
    let ties = "--@ four-loops/domains: src/engine, src/answer\nfact NoPlan { no Plan }\n";
    let files = [
        (ENGINE, "sig Plan {}\n"),
        ("src/engine/step/.concepts/step.als", "sig Step { of: one Plan }\n"),
        (ANSWER, "sig Answer {}\n"),
        (TIES, ties),
    ];
    let output = domains(RELATION, &files).run(&["check"], "").stdout();
    let vacuous = starting(&output, "error: not vacuous: Plan: ");
    let [vacuous] = vacuous.as_slice() else { panic!("one line for Plan: {output}") };
    assert!(vacuous.ends_with(" (in src/answer, src/engine, src/engine/step)"), "{output}");
}

/// A name of `four-loops/domains` is a folder below the file's store that holds a store.
#[test]
fn a_tie_that_names_no_domain_is_an_error() {
    let ties = "--@ four-loops/domains: src/engine, src/nowhere\nfact Some { some Plan }\n";
    let output = domains(RELATION, &[(ENGINE, "sig Plan {}\n"), (TIES, ties)]).run(&["check"], "").stdout();
    let told = "error: ties: ties.als: `four-loops/domains` names src/nowhere, which holds no store of its own below \
                this file's";
    assert!(output.lines().any(|line| line == told), "{output}");
    assert!(!output.contains("names src/engine,"), "{output}");
}

/// A file of ties holds one set of domains, read above each fact and assertion, and the
/// annotation stands above nothing else.
#[test]
fn a_file_of_ties_with_two_sets_is_an_error() {
    let ties = "--@ four-loops/domains: src/engine, src/answer\nfact Both { some Plan }\n\n\
                --@ four-loops/domains: src/engine\nfact One { some Answer }\n\n\
                --@ four-loops/aux\n--@ four-loops/domains: src/engine\nsig Link {}\n";
    let files = [(ENGINE, "sig Plan {}\n"), (ANSWER, "sig Answer {}\n"), (TIES, ties)];
    let output = domains(RELATION, &files).run(&["check"], "").stdout();
    let errors = starting(&output, "error: ties: ");
    let two = "error: ties: ties.als:5: every fact and assertion of a file of ties names the same domains, here \
               src/answer, src/engine";
    assert!(errors.contains(&two), "{output}");
    let misplaced = "error: ties: ties.als:8: `four-loops/domains` stands above a fact or an assertion only";
    assert!(errors.contains(&misplaced), "{output}");
    assert!(!output.contains("ties.als:2:"), "the first set is the file's: {output}");
}

/// A file of ties that stands in a store above the nearest common one of its domains is
/// advised to move there; one in that store is not.
#[test]
fn a_tie_far_above_its_domains_is_advised() {
    let ties = "--@ four-loops/domains: src/lib/engine, src/lib/answer\nfact Some { some Plan }\n";
    let files = [
        ("src/lib/.concepts/library.als", "sig Library {}\n"),
        ("src/lib/engine/.concepts/plan.als", "sig Plan {}\n"),
        ("src/lib/answer/.concepts/answer.als", "sig Answer {}\n"),
        (TIES, ties),
    ];
    let project = domains(RELATION, &files);
    let output = project.run(&["check"], "").stdout();
    let advice = "warning: ties: ties.als: its domains meet in src/lib/.concepts/: move it there";
    assert!(output.lines().any(|line| line == advice), "{output}");
    std::fs::remove_file(project.root().join(TIES)).unwrap();
    project.write("src/lib/.concepts/ties.als", &ties.replace("src/lib/", ""));
    let output = project.run(&["check"], "").stdout();
    assert!(starting(&output, "warning: ties:").is_empty(), "{output}");
    assert!(starting(&output, "error: ties:").is_empty(), "{output}");
}

/// Sibling domains may each declare a name, until a tie assembles them into one module: then
/// Alloy's error is followed by the file of ties and the remedy.
#[test]
fn a_name_that_two_tied_domains_declare_is_explained() {
    let files = [(ENGINE, "sig Plan {}\n"), ("src/answer/.concepts/plan.als", "sig Plan { reads: set Relation }\n")];
    let project = domains(RELATION, &files);
    let output = project.run(&["check"], "").stdout();
    assert!(starting(&output, "error: specification:").is_empty(), "untied, each is its own: {output}");
    project.write(TIES, "--@ four-loops/domains: src/engine, src/answer\nfact Some { some Plan }\n");
    let output = project.run(&["check"], "").stdout();
    let errors = starting(&output, "error: specification: ");
    let [error] = errors.as_slice() else { panic!("one error, shared: {output}") };
    assert!(error.contains("\"Plan\" is already the name of"), "{error}");
    let remedy = "; ties.als assembles the domains that it ties into one module, where a name is declared once: \
                  rename one of the two, or move the shared declaration to a store above both (in src/answer, \
                  src/engine)";
    assert!(error.ends_with(remedy), "{error}");
}

/// A domain uses its own concepts and those of the stores above it: a sibling's, without a tie,
/// cannot be found; with one, its own file still may not name them, only a fact of ties.
#[test]
fn a_domain_that_uses_a_sibling_without_a_tie_is_an_error() {
    let files = [(ENGINE, "sig Plan { answers: set Answer }\n"), (ANSWER, "sig Answer {}\n")];
    let project = domains(RELATION, &files);
    let output = project.run(&["check"], "").stdout();
    let reason = "a domain uses its own concepts and those of the stores above it; a fact of ties names both";
    let errors = starting(&output, "error: specification: ");
    let [error] = errors.as_slice() else { panic!("one error: {output}") };
    assert!(error.contains("plan.als:1:") && error.contains("The name \"Answer\" cannot be found"), "{error}");
    assert!(error.ends_with(&format!("; {reason} (in src/engine)")), "{error}");
    project.write(TIES, "--@ four-loops/domains: src/engine, src/answer\nfact Some { some Plan }\n");
    let output = project.run(&["check"], "").stdout();
    let told =
        format!("error: domains: {ENGINE}:1: Plan names Answer, which the store of src/answer declares: {reason}");
    assert!(output.lines().any(|line| line == told), "{output}");
}

/// The root's assembly holds no domain's file: a root file that names a domain's declaration
/// cannot find it, and the check says why.
#[test]
fn the_root_that_uses_a_domain_is_an_error_with_its_reason() {
    let project = domains("sig Relation { plans: set Plan }\n", &[(ENGINE, "sig Plan {}\n")]);
    let output = project.run(&["check"], "").stdout();
    let errors = starting(&output, "error: specification: ");
    let [error] = errors.as_slice() else { panic!("one error: {output}") };
    assert!(error.contains("The name \"Plan\" cannot be found"), "{error}");
    assert!(error.ends_with("; a domain may use the root's concepts, never the reverse (in the root)"), "{error}");
}

/// A concept's name is unique among a file's stores: a domain cannot redefine one of a store
/// above it, while siblings may share one.
#[test]
fn a_concept_redefined_below_is_an_error() {
    let project = domains("sig Relation {}\n", &[(ENGINE, "sig Plan {}\n")]);
    project.write(".concepts/concepts.en-GB.md", &entry("Relation", "Relation", "Rows."));
    project.write("src/engine/.concepts/relation.als", "sig Relation {}\n");
    project.write("src/engine/.concepts/relation.en-GB.md", &entry("Relation", "Relation", "Rows again."));
    let output = project.run(&["check"], "").stdout();
    let told = "error: domains: src/engine/.concepts/relation.en-GB.md: Relation is a concept of the root's store \
                already: a domain cannot redefine a concept of a store above it";
    assert!(output.lines().any(|line| line == told), "{output}");
    assert!(output.contains("\"Relation\" is already the name of"), "Alloy agrees: {output}");
}

/// A file of ties declares no concept: a signature or a parameterless function there needs
/// `--@ four-loops/aux`.
#[test]
fn a_tie_declares_no_concept() {
    let ties = "--@ four-loops/domains: src/engine, src/answer\nfact Some { some Plan + Answer }\n\nsig Link {}\n";
    let files = [(ENGINE, "sig Plan {}\n"), (ANSWER, "sig Answer {}\n"), (TIES, ties)];
    let project = domains(RELATION, &files);
    let output = project.run(&["check"], "").stdout();
    let told = "error: ties: ties.als:4: a file of ties declares no concept: mark Link `--@ four-loops/aux`, or move \
                it to its store";
    assert!(output.lines().any(|line| line == told), "{output}");
    project.write(TIES, &ties.replace("sig Link", "--@ four-loops/aux\nsig Link"));
    let output = project.run(&["check"], "").stdout();
    assert!(starting(&output, "error: ties:").is_empty(), "{output}");
}

/// A failure of the root's files, which every assembly holds, prints once, with the names of
/// the assemblies that found it.
#[test]
fn a_failure_of_the_root_prints_once() {
    let project = domains("sig A {}\nsig B { f: set A }\nfact { no B }\n", &[(ENGINE, "sig Plan {}\n")]);
    let output = project.run(&["check"], "").stdout();
    let vacuous = starting(&output, "error: not vacuous: B: ");
    let [vacuous] = vacuous.as_slice() else { panic!("one line for B: {output}") };
    assert!(vacuous.ends_with(" (in the root, src/engine)"), "{output}");
}

/// The cache keys each assembly by its digest: an unchanged one starts no JVM, while a changed
/// one runs.
#[test]
fn an_unchanged_assembly_comes_from_the_cache() {
    let project = domains(RELATION, &[(ENGINE, "sig Plan { reads: set Relation }\n")]);
    let summaries = |project: &Project| {
        let output = project.run(&["check"], "").stdout();
        starting(&output, "alloy: ").into_iter().map(str::to_owned).collect::<Vec<_>>()
    };
    let first = summaries(&project);
    assert_eq!(first.len(), 2, "{first:?}");
    let again = summaries(&project);
    assert!(again.iter().all(|line| line.ends_with(", cached")), "{again:?}");
    project.write(ENGINE, "sig Plan { reads: set Relation, writes: set Relation }\n");
    let changed = summaries(&project);
    assert!(changed[0].starts_with("alloy: the root: ") && changed[0].ends_with(", cached"), "{changed:?}");
    assert!(changed[1].starts_with("alloy: src/engine: ") && changed[1].ends_with(", ran"), "{changed:?}");
}

/// An entry is stamped and checked in its own store's assembly: a domain's fact that names a
/// root's signature leaves the root's entry in step, and the domain's entry is in step with
/// its own.
#[test]
fn an_entry_is_stamped_and_checked_in_its_own_stores_assembly() {
    let plan = "sig Plan { reads: set Relation }\nfact Read { all r: Relation | some reads.r }\n";
    let project = domains("sig Relation {}\n", &[(ENGINE, plan)]);
    project.write(".concepts/concepts.en-GB.md", &entry("Relation", "Relation", "Rows."));
    project.write("src/engine/.concepts/plan.en-GB.md", &entry("Plan", "Plan", "An order (`Read`)."));
    project.ok(&["decision", "new", "--id", "R1", "--title", "Plans read relations"]);
    project.ok(&["adopt", "--decision", "R1"]);
    assert_eq!(project.accept("R1", "Yes.").code(), 0);
    let run = project.run(&["check"], "");
    assert_eq!(run.code(), 0, "{}", run.stdout());
    assert!(starting(&run.stdout(), "error: translations").is_empty(), "{}", run.stdout());
}

/// Ties are not taken transitively: a third domain, tied to one of a tie's domains by another
/// file, is not in the assembly of the tie's other domain.
#[test]
fn a_tie_of_a_tied_domain_is_not_taken() {
    let files = [
        (ENGINE, "sig Plan {}\n"),
        (ANSWER, "sig Answer {}\n"),
        ("src/catalogue/.concepts/book.als", "sig Book {}\nfact NoBook { no Book }\n"),
        (TIES, "--@ four-loops/domains: src/engine, src/answer\nfact Some { some Plan }\n"),
        (".concepts/more-ties.als", "--@ four-loops/domains: src/answer, src/catalogue\nfact Read { some Answer }\n"),
    ];
    let output = domains(RELATION, &files).run(&["check"], "").stdout();
    let vacuous = starting(&output, "error: not vacuous: Book: ");
    let [vacuous] = vacuous.as_slice() else { panic!("one line for Book: {output}") };
    assert!(vacuous.ends_with(" (in src/answer, src/catalogue)"), "not the engine's: {output}");
}

/// A tied domain comes into an assembly with its stores, those above it on its path, and not
/// with a store nested below it.
#[test]
fn a_tied_domain_comes_with_the_stores_above_it() {
    let files = [
        (ENGINE, "sig Plan {}\n"),
        ("src/engine/deep/.concepts/deep.als", "sig Deep {}\nfact NoDeep { no Deep }\n"),
        (ANSWER, "sig Answer {}\nfact NoAnswer { no Answer }\n"),
        ("src/answer/step/.concepts/step.als", "sig Step { of: lone Answer }\n"),
        (TIES, "--@ four-loops/domains: src/engine, src/answer/step\nfact Some { some Plan }\n"),
    ];
    let output = domains(RELATION, &files).run(&["check"], "").stdout();
    assert!(starting(&output, "error: specification:").is_empty(), "the step names its store's Answer: {output}");
    let answer = starting(&output, "error: not vacuous: Answer: ");
    let [answer] = answer.as_slice() else { panic!("one line for Answer: {output}") };
    assert!(answer.ends_with(" (in src/answer, src/answer/step, src/engine, src/engine/deep)"), "{output}");
    let deep = starting(&output, "error: not vacuous: Deep: ");
    let [deep] = deep.as_slice() else { panic!("one line for Deep: {output}") };
    assert!(deep.ends_with(" (in src/engine/deep)"), "no tie brings a store below its domain: {output}");
}
