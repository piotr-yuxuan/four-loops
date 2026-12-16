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
    project.ok(&["init"]);
    project.write(".concepts/spec/concepts.als", spec);
    project.write(".concepts/four-loops.toml", settings);
    project
}

const SETTINGS: &str = "[spec]\nroot = \"spec/concepts.als\"\nscope = 3\nconfirm_scope = 5\n";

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
        "module concepts\nsig Relation { columns: set Column }\nsig Column {}\n\
         fact OneHome { all c: Column | lone columns.c }\n\
         fun base: set Relation { Relation - columns.Column.~columns }\n\
         assert Homes { all c: Column | lone columns.c }\ncheck Homes for 3\n",
        SETTINGS,
    );
    assert_eq!(verdicts(&project, &[]), Vec::<String>::new());
}

#[test]
fn a_contradiction_is_found_and_its_facts_named() {
    let project = store("module concepts\nsig A {}\nfact Some { some A }\nfact None { no A }\n", SETTINGS);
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
    let project = store("module concepts\nsig A {}\nsig B { f: set A }\nfact { no B }\n", SETTINGS);
    let found = verdicts(&project, &[]);
    assert!(
        found.iter().any(|line| line.starts_with("error: not vacuous: B: no instance has it non-empty, up to scope 5"))
    );
    assert!(found.iter().any(|line| line.starts_with("error: not vacuous: B.f:")));
    assert!(!found.iter().any(|line| line.starts_with("error: not vacuous: A:")), "{found:#?}");
}

#[test]
fn a_concept_that_needs_more_atoms_than_the_scope_is_not_vacuous() {
    let spec = "module concepts\nsig A {}\nsig B { s: set A }\nfact { all b: B | #b.s = 4 }\n";
    let found = verdicts(&store(spec, SETTINGS), &[]);
    assert!(!found.iter().any(|line| line.contains("not vacuous")), "scope 5 refutes the failure at 3: {found:#?}");
}

#[test]
fn a_term_defined_twice_is_found_and_only_it() {
    let spec = "module concepts\nsig A { f, g: set A }\n\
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
    let spec = "module concepts\nsig B {}\nsig A { f, g, h: set B }\nfact Same { all a: A | a.g = a.f }\n";
    let found = verdicts(&store(spec, SETTINGS), &[]);
    let derivable: Vec<&String> = found.iter().filter(|line| line.starts_with("error: independent:")).collect();
    assert_eq!(derivable.len(), 2, "f and g each fix the other: {found:#?}");
    assert!(derivable.iter().any(|line| line.starts_with("error: independent: A.f: fixed by the other concepts")));
    assert!(derivable.iter().any(|line| line.starts_with("error: independent: A.g: fixed by the other concepts")));
}

#[test]
fn a_subset_signature_that_a_fact_fixes_is_derivable() {
    let spec = "module concepts\nsig C {}\nsig B { r: set C }\nsig A in B {}\nfact Defined { A = r.C }\n";
    let found = verdicts(&store(spec, SETTINGS), &[]);
    assert!(
        found.iter().any(|line| line.starts_with("error: independent: A: fixed by the other concepts")),
        "{found:#?}"
    );
    assert!(!found.iter().any(|line| line.starts_with("error: independent: B.r")), "{found:#?}");
}

#[test]
fn a_failing_assertion_shows_its_counterexample_and_expect_turns_it_round() {
    let spec = "module concepts\nsig A { f: set A }\nassert Symmetric { f = ~f }\n";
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
    let spec = "module concepts\nsig Node {}\nvar sig Active in Node {}\nfact Grow { always Active in Active' }\n\
                assert Kept { always all n: Active | after n in Active }\ncheck Kept for 3 but 4 steps\n";
    let project = store(spec, SETTINGS);
    assert_eq!(verdicts(&project, &[]), Vec::<String>::new());
    let report = project.run(&["check"], "").stdout();
    assert!(report.contains("alloy: 5 of 5 checks passed"), "consistent, three not applicable, Kept:\n{report}");
}

#[test]
fn shortcuts_change_the_runs_and_not_the_verdicts() {
    let spec = "module concepts\nsig B {}\nsig A { f, g, h: set B }\nfact Same { all a: A | a.g = a.f }\n\
                fun all1: A -> B { f + h }\nfun all2: A -> B { h + g }\n";
    let shortcuts = verdicts(&store(spec, SETTINGS), &[]);
    let alone = verdicts(&store(spec, &format!("{SETTINGS}shortcuts = false\n")), &[]);
    assert!(shortcuts.iter().any(|line| line.starts_with("error: distinct: all1 and all2")), "{shortcuts:#?}");
    assert_eq!(shortcuts, alone);
}

#[test]
fn symbolic_bounds_give_the_same_outcomes_with_more_clauses() {
    let spec = "module concepts\nsig B {}\nsig A { f, g: set B, next: lone A }\nsig C in A {}\n\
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
    let spec = "module concepts\nabstract sig Msg {}\none sig M1, M2 extends Msg {}\nvar sig Pending in Msg {}\n\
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
    let spec = "module concepts\nsig B {}\nsig A { a, b, c, d, e, f: set B }\n\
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
    let spec = "module concepts\nsig A { r: set A }\n\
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
    let spec = "module concepts\nsig B {}\nsig signal in B {}\nsig sigma in B {}\n";
    let found = verdicts(&store(spec, SETTINGS), &[]);
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn facts_that_need_more_atoms_than_the_scope_are_not_a_contradiction() {
    let found = verdicts(&store("module concepts\nsig A {}\nfact Four { #A = 4 }\n", SETTINGS), &[]);
    assert!(!found.iter().any(|line| line.contains("consistent")), "scope 5 holds four atoms: {found:#?}");
}

#[test]
fn a_consistency_check_whose_confirming_run_passes_its_deadline_is_undecided() {
    // The facts need four atoms, so scope 3 holds no instance; scope 80 holds one, but the
    // closure over 80 atoms takes far longer than the second that the deadline gives.
    let spec = "module concepts\nsig A { r: set A }\n\
                fact Chain { some disj a, b, c, d: A | b in a.r and c in b.r and d in c.r and a not in a.^r }\n\
                fact Total { all x: A | some x.r }\n";
    let settings = "[spec]\nroot = \"spec/concepts.als\"\nscope = 3\nconfirm_scope = 80\n\n[alloy]\ntimeout = 1\n";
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
    let project = store("module concepts\n\nsig Book {}\n", SETTINGS);
    let entry = "+++\nconcept = \"Book\"\ntier = \"kernel\"\nalloy = [\"Book\"]\n+++\n\n# Book\n\nA book.\n";
    project.write(".concepts/en/book.md", entry);
    project.ok(&["decision", "new", "--id", "R1", "--title", "A book is a concept"]);
    project.ok(&["adopt", "--decision", "R1"]);
    let changed = "module concepts\n\nsig Book { next: lone Book }\n";
    let write = project.run(&["write", "spec/concepts.als", "--decision", "R1"], changed);
    assert_eq!(write.code(), 0, "{}", write.stderr());
    let run = project.run(&["freeze"], "");
    assert_eq!(run.code(), 1, "{}{}", run.stdout(), run.stderr());
    assert!(run.stderr().contains("en/book.md is out of step"), "{}", run.stderr());
    assert!(open(&project));
}

/// Undecided is no pass (`docs/reference/commands.md`, status 3), so a store whose check is
/// undecided is not frozen: here the specification passes at a confirming scope of 5, then the
/// settings ask for 80 within a second. Its own command, at the four atoms that its facts
/// need, replaces Alloy's default one, which would find no instance at scope 3.
#[test]
fn a_store_whose_check_is_undecided_cannot_be_frozen() {
    let spec = "module concepts\n--@ aux\nsig A { r: set A }\n\
                fact Chain { some disj a, b, c, d: A | b in a.r and c in b.r and d in c.r and a not in a.^r }\n\
                fact Total { all x: A | some x.r }\nrun Chain {} for 4\n";
    let project = store(spec, SETTINGS);
    project.ok(&["decision", "new", "--id", "R1", "--title", "A chain of four"]);
    project.ok(&["adopt", "--decision", "R1"]);
    let check = project.run(&["check"], "");
    assert_eq!(check.code(), 0, "the store passes first:\n{}", check.stdout());
    let settings = "[spec]\nroot = \"spec/concepts.als\"\nscope = 3\nconfirm_scope = 80\n\n[alloy]\ntimeout = 1\n";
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

const SOME_A: &str = "module c\nsig A {}\nsig B {}\nfact { some A }\n";

/// A project whose settings, edited by hand and not adopted, name a root module outside
/// `spec/`, `model/c.als`: `adopt` refuses such settings, yet `check` reads the settings as
/// they are, and must still read that root and the modules beside it.
fn outside() -> Project {
    common::alloy();
    let project = Project::new();
    project.ok(&["init"]);
    project.write(".concepts/model/c.als", SOME_A);
    project.write(".concepts/four-loops.toml", &SETTINGS.replace("spec/concepts.als", "model/c.als"));
    project
}

#[test]
fn an_adoption_that_cannot_stamp_every_entry_stamps_none() {
    let project = store("module concepts\nsig Relation {}\nsig View {}\n", SETTINGS);
    let ruling = "id = \"R1\"\nkind = \"ruling\"\nstatus = \"accepted\"\ntitle = \"The kernel\"\n";
    project.write(".concepts/decisions/R1.toml", ruling);
    project.ok(&["adopt", "--decision", "R1"]);
    let relation =
        "+++\nconcept = \"Relation\"\ntier = \"kernel\"\nalloy = [\"Relation\"]\n+++\n\n# Relation\n\nRows.\n";
    // It translates a declaration that the specification lacks, so no fragment stamps it.
    let view = "+++\nconcept = \"View\"\ntier = \"kernel\"\nalloy = [\"Nothing\"]\n+++\n\n# View\n\nA query.\n";
    project.write(".concepts/en/relation.md", relation);
    project.write(".concepts/en/view.md", view);
    let run = project.run(&["adopt", "en/relation.md", "en/view.md"], "");
    assert_ne!(run.code(), 0, "{}", run.stdout());
    assert_eq!(project.read(".concepts/en/relation.md"), relation, "stamped alone:\n{}", run.stderr());
}

#[test]
fn tampering_is_found_after_a_cached_check_and_a_changed_setting_misses_the_cache() {
    let project = store("module concepts\nsig A { f: set A }\n", SETTINGS);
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

#[test]
fn an_edit_of_a_root_outside_spec_runs_alloy_again() {
    let project = outside();
    assert_eq!(verdicts(&project, &[]), Vec::<String>::new());
    project.write(".concepts/model/c.als", &format!("{SOME_A}fact {{ no A }}\n"));
    let (output, summary) = check(&project);
    assert!(
        output.contains("error: consistent: the specification: no instance satisfies every fact"),
        "the contradiction is found:\n{output}"
    );
    assert!(summary.ends_with(", ran"), "not from the cache:\n{output}");
}

#[test]
fn a_root_outside_spec_is_checked_without_a_spec_folder() {
    let project = outside();
    // git keeps no empty folder, so a clone of this store has no `spec/`.
    std::fs::remove_dir(project.root().join(".concepts/spec")).unwrap();
    let run = project.run(&["check"], "");
    let output = run.stdout();
    assert!(
        output.lines().any(|line| line.starts_with("alloy:") && line.ends_with(", ran")),
        "the root is checked:\n{output}\n{}",
        run.stderr()
    );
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
    assert!(untranslated.iter().any(|line| line.contains("B has no English entry")), "{untranslated:?}");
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
