//! The claims of a concept, `CONCEPT.als`, checked by `four-loops check`: each file plants the
//! defect that Alloy must find, a contradiction, a vacuous signature, an idea declared twice, a
//! derivable field beside a free one, a subset signature that a fact fixes, an action that can never
//! happen, an assertion that nothing checks, a word of time, a claim that breaks; a sound file
//! passes, and a failure that a larger scope refutes is not reported. Expectations come
//! from the meaning of each file; the form of a finding, the exit statuses and what the cache may
//! serve, from `docs/reference/`.

mod common;

use common::{CountedJava, Project, Run};

/// The settings of a deadline of one second, the scopes given.
const HURRIED: &str = "\n[claims]\nscope = 3\ntimeout = 1\n";

/// A project with one concept, whose claims are these, and its settings under `[claims]`, if any.
fn project(claims: &str, settings: &str) -> Project {
    common::alloy();
    let project = Project::new();
    project.configure(settings);
    project.concept("shelf", &common::entry("Shelf"), Some(claims));
    project
}

/// What a check finds of the claims, each finding from the name of its check on, or from its line when
/// it has one: `3: static: ...`.
fn findings(run: &Run) -> Vec<String> {
    assert!([0, 1].contains(&run.code()), "the check did not run:\n{}\n{}", run.stdout(), run.stderr());
    let output = run.stdout();
    let of_claims = output.lines().filter_map(|line| line.strip_prefix("error: claim: src/shelf/CONCEPT.als:"));
    of_claims.map(|line| line.trim_start().to_owned()).collect()
}

/// What a check finds of these claims, under the default settings.
fn found(claims: &str) -> Vec<String> {
    findings(&project(claims, "").run(&["check"], ""))
}

/// The line that sums the claims up.
fn summary(run: &Run) -> String {
    run.stdout().lines().find(|line| line.starts_with("claims: ")).unwrap_or_default().to_owned()
}

#[test]
fn sound_claims_pass_every_check() {
    let found = found(
        "sig Relation { columns: set Column }\nsig Column {}\n\
         fact OneHome { all c: Column | lone columns.c }\n\
         fun base: set Relation { Relation - columns.Column.~columns }\n\
         assert Homes { all c: Column | lone columns.c }\ncheck Homes for 3\n",
    );
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn a_contradiction_is_found_and_its_facts_named_by_their_lines() {
    let found = found("sig A {}\nfact Some { some A }\n\nfact None { no A }\n");
    let [contradiction] = found.as_slice() else { panic!("one contradiction: {found:#?}") };
    assert!(contradiction.starts_with("consistent: "), "{contradiction}");
    assert!(contradiction.contains("no instance satisfies every fact"), "{contradiction}");
    for (line, fact) in [(2, "some A"), (4, "no A")] {
        assert!(contradiction.contains(&format!("CONCEPT.als:{line}")), "{contradiction}");
        assert!(contradiction.contains(fact), "{contradiction}");
    }
}

#[test]
fn a_vacuous_signature_is_named() {
    let found = found("sig A {}\nsig B { f: set A }\nfact { no B }\n");
    assert!(found.iter().any(|line| line.starts_with("not vacuous: B: no instance has it non-empty, up to scope 5")));
    assert!(found.iter().any(|line| line.starts_with("not vacuous: B.f:")), "{found:#?}");
    assert!(!found.iter().any(|line| line.starts_with("not vacuous: A:")), "{found:#?}");
}

#[test]
fn a_signature_that_needs_more_atoms_than_the_scope_is_not_vacuous() {
    let found = found("sig A {}\nsig B { s: set A }\nfact { all b: B | #b.s = 4 }\n");
    assert!(!found.iter().any(|line| line.contains("not vacuous")), "scope 5 refutes the failure at 3: {found:#?}");
}

#[test]
fn an_idea_declared_twice_is_found_and_only_it() {
    let found = found(
        "sig A { f, g: set A }\n\
         fun reach: A -> A { ^f }\nfun reachAgain: A -> A { f + f.^f }\n",
    );
    let distinct: Vec<&String> = found.iter().filter(|line| line.starts_with("distinct:")).collect();
    assert_eq!(distinct.len(), 1, "{found:#?}");
    assert!(distinct[0].starts_with("distinct: reach and reachAgain: no instance tells them apart"), "{found:#?}");
    assert!(distinct[0].ends_with(": one idea is declared twice"), "{found:#?}");
}

#[test]
fn a_derivable_field_is_found_beside_a_free_one() {
    let found = found("sig B {}\nsig A { f, g, h: set B }\nfact Same { all a: A | a.g = a.f }\n");
    let derivable: Vec<&String> = found.iter().filter(|line| line.starts_with("independent:")).collect();
    assert_eq!(derivable.len(), 2, "f and g each fix the other: {found:#?}");
    assert!(derivable.iter().any(|line| line.starts_with("independent: A.f: fixed by the other declarations")));
    assert!(derivable.iter().any(|line| line.starts_with("independent: A.g: fixed by the other declarations")));
}

#[test]
fn a_subset_signature_that_a_fact_fixes_is_derivable() {
    let found = found("sig C {}\nsig B { r: set C }\nsig A in B {}\nfact Defined { A = r.C }\n");
    assert!(found.iter().any(|line| line.starts_with("independent: A: fixed by the other declarations")), "{found:#?}");
    assert!(!found.iter().any(|line| line.starts_with("independent: B.r")), "{found:#?}");
}

#[test]
fn a_claim_that_breaks_shows_its_counterexample_and_expect_turns_it_round() {
    let claims = "sig A { f: set A }\nassert Symmetric { f = ~f }\n";
    let broken = found(&format!("{claims}check Symmetric for 3\n"));
    assert!(
        broken.iter().any(|line| line.starts_with("asserted: Symmetric: a counterexample exists: ")),
        "{broken:#?}"
    );
    let expected = found(&format!("{claims}check Symmetric for 3 expect 1\n"));
    assert!(!expected.iter().any(|line| line.contains("asserted")), "{expected:#?}");
}

/// The words of time that a check refuses in these claims, each with its line.
fn refused(claims: &str) -> Vec<String> {
    let found = found(claims);
    let refused = found.iter().map(|line| {
        let (word, says) = line.split_once(": claims know no time: ").expect(line);
        assert!(says.contains("`pred act[pre, post: State, ...]`"), "it says what to write: {says}");
        word.to_owned()
    });
    refused.collect()
}

#[test]
fn a_claim_about_time_is_refused() {
    assert_eq!(
        refused("sig Node { var next: lone Node }\nvar sig Active in Node {}\nfact { some Node }\n"),
        ["1: static: `var`", "2: static: `var`"]
    );
}

/// Each operator of `docs/reference/claims.md`, in every place where one may stand.
#[test]
fn an_operator_of_time_without_var_is_refused() {
    let claims = "sig A { f: set A, g: set A' } {\nalways some f }\n\
                  fact { eventually some A }\n\
                  fact { some A ; some f }\n\
                  pred p[a: A] { after a in a.f }\n\
                  fun q: set A { { a: A | before a in a.f } }\n\
                  assert Kept { historically some A }\n\
                  check Kept\n\
                  check { once some A }\n\
                  fact { (some A until some f) or (some A releases some f) }\n\
                  fact { (some A since some f) or\n(some A triggered some f) }\n";
    let expected = [
        (1, "'"),
        (2, "always"),
        (3, "eventually"),
        (4, ";"),
        (5, "after"),
        (6, "before"),
        (7, "historically"),
        (9, "once"),
        (10, "releases"),
        (10, "until"),
        (11, "since"),
        (12, "triggered"),
    ];
    assert_eq!(refused(claims), expected.map(|(line, word)| format!("{line}: static: `{word}`")));
}

#[test]
fn a_story_that_speaks_of_time_is_refused() {
    let claims = "sig A { f: set A }\npred p[a: A] { some a.f }\nrun Story { some a: A | after p[a] } for 3\n";
    assert_eq!(refused(claims), ["3: static: `after`"]);
}

/// The claims of a shelf over two moments, `take` and `put` its actions; the example of an action that
/// its own conditions forbid is planted in `put`.
const MOMENTS: &str = "sig Book {}\nsig State { held: set Book }\n\
                       pred take[pre, post: State, b: Book] { b in pre.held and post.held = pre.held - b }\n";

#[test]
fn an_action_that_can_never_happen_is_found() {
    let found =
        found(&format!("{MOMENTS}pred put[pre, post: State, b: Book] {{\n  b in pre.held and b not in pre.held\n}}\n"));
    let [forbidden] = found.as_slice() else { panic!("put, and not take: {found:#?}") };
    assert!(forbidden.starts_with("4: not vacuous: put: nothing satisfies it up to scope 5"), "{forbidden}");
    assert!(forbidden.contains("`run put expect 0`"), "how to say that it is meant: {forbidden}");
}

#[test]
fn an_action_that_needs_more_atoms_than_the_scope_can_happen() {
    let claims = format!("{MOMENTS}pred fill[pre, post: State] {{ no pre.held and #post.held = 4 }}\n");
    assert_eq!(found(&claims), Vec::<String>::new());
}

/// Six moments fit neither the scope nor the confirming one. A `run` that only uses the predicate in its
/// block does not name it.
#[test]
fn a_story_that_a_run_names_is_left_to_it() {
    let story = format!("{MOMENTS}pred story[a: State] {{ #State = 6 and a in State }}\n");
    assert_eq!(found(&format!("{story}run story for 6\n")), Vec::<String>::new());
    assert_eq!(found(&format!("{story}again: run story for 6\n")), Vec::<String>::new());
    let used = found(&format!("{story}run Used {{ some a: State | story[a] }} for 6\n"));
    assert!(matches!(used.as_slice(), [one] if one.starts_with("4: not vacuous: story: ")), "{used:#?}");
    let never = format!("{MOMENTS}pred never[s: State] {{ some s and no s }}\nrun never expect 0\n");
    assert_eq!(found(&never), Vec::<String>::new(), "a predicate declared on purpose never to hold");
}

#[test]
fn a_predicate_that_alloy_cannot_run_costs_no_other_verdict() {
    let claims = "sig Item {}\nsig State { held: set Item }\n\
                  pred covered[s: State] { all x: set Item | x in s.held or some x }\n\
                  pred never[s: State] { some s and no s }\n\
                  assert Covered { all s: State | covered[s] }\ncheck Covered for 3\n";
    let run = project(claims, "").run(&["check"], "");
    let found = findings(&run);
    assert!(matches!(found.as_slice(), [one] if one.starts_with("4: not vacuous: never: ")), "{found:#?}");
    let note = "note: claim: src/shelf/CONCEPT.als:3: not vacuous: covered: ";
    assert!(run.stdout().lines().any(|line| line.starts_with(note)), "{}", run.stdout());
    let sound = project(&claims.replace("some s and no s", "some s"), "").run(&["check"], "");
    assert_eq!(sound.code(), 0, "a note fails nothing:\n{}", sound.stdout());
}

#[test]
fn an_assertion_that_no_command_checks_is_an_error() {
    let found = found("sig A {}\nassert Lost { no none }\nassert Kept { no none }\ncheck Kept\ncheck { no none }\n");
    let [lost] = found.as_slice() else { panic!("one assertion was never asked: {found:#?}") };
    assert!(lost.starts_with("asserted: Lost: ") && lost.contains("`check Lost`"), "{lost}");
}

#[test]
fn a_labelled_check_asks_its_assertion() {
    assert_eq!(found("sig A {}\nassert Kept { no none }\nlabelled: check Kept for 3\n"), Vec::<String>::new());
}

#[test]
fn a_command_past_its_deadline_is_undecided_and_never_cached() {
    let claims = "sig A { r: set A }\n\
                  run Heavy { some a: A | a not in a.^r and #A = 40 and all b: A | some b.r } for 80 but 7 int\n";
    let project = project(claims, HURRIED);
    for _ in 0..2 {
        let run = project.run(&["check"], "");
        let output = run.stdout();
        assert_eq!(run.code(), 3, "{output}");
        assert!(output.lines().last().is_some_and(|line| line.starts_with("undecided: ")), "{output}");
        // `Heavy` passes the deadline; on a loaded machine the first command, which warms the
        // JVM up, may pass it first, and a consistency check that does stops the others.
        assert!(output.contains("undecided: a command passed its deadline of 1 s"), "{output}");
        assert!(summary(&run).ends_with(", ran"), "not from the cache:\n{output}");
    }
}

#[test]
fn a_subset_signature_whose_name_starts_like_the_keyword_is_still_checked() {
    assert_eq!(found("sig B {}\nsig signal in B {}\nsig sigma in B {}\n"), Vec::<String>::new());
}

#[test]
fn facts_that_need_more_atoms_than_the_scope_are_not_a_contradiction() {
    let found = found("sig A {}\nfact Four { #A = 4 }\n");
    assert!(!found.iter().any(|line| line.contains("consistent")), "scope 5 holds four atoms: {found:#?}");
}

/// The facts need four atoms, so scope 3 holds no instance; scope 80 holds one, but the closure
/// over 80 atoms takes far longer than the second that the deadline gives.
#[test]
fn a_consistency_check_whose_confirming_run_passes_its_deadline_is_undecided() {
    let claims = "sig A { r: set A }\n\
                  fact Chain { some disj a, b, c, d: A | b in a.r and c in b.r and d in c.r and a not in a.^r }\n\
                  fact Total { all x: A | some x.r }\n";
    let run = project(claims, &format!("{HURRIED}confirm_scope = 80\n")).run(&["check"], "");
    let output = run.stdout();
    assert_eq!(run.code(), 3, "{output}");
    assert!(output.contains("undecided: a command passed its deadline of 1 s"), "{output}");
    assert!(!output.contains("no instance satisfies every fact"), "scope 80 was never decided:\n{output}");
}

#[test]
fn unchanged_claims_come_from_the_cache_and_a_changed_scope_misses_it() {
    let project = project("sig A { f: set A }\n", "");
    let ending = |args: &[&str]| {
        let line = summary(&project.run(args, ""));
        line.rsplit(", ").next().unwrap_or_default().to_owned()
    };
    assert_eq!(ending(&["check"]), "ran");
    assert_eq!(ending(&["check"]), "cached", "an unchanged file starts no JVM");
    assert_eq!(ending(&["check", "--fresh"]), "ran");
    project.configure("\n[claims]\nscope = 4\n");
    assert_eq!(ending(&["check"]), "ran");
}

#[test]
fn claims_that_do_not_parse_are_an_error_with_its_place() {
    let run = project("sig A {}\nsig B { f: one Nope }\n", "").run(&["check"], "");
    assert_eq!(run.code(), 1, "{}\n{}", run.stdout(), run.stderr());
    let named = |line: &str| {
        line.starts_with("error: claim: ") && line.contains("src/shelf/CONCEPT.als:2") && line.contains("Nope")
    };
    assert!(run.stdout().lines().any(named), "{}", run.stdout());
}

/// Claims without an Alloy to check them are undecided, whichever part of it is missing.
#[test]
fn claims_without_an_alloy_to_check_them_are_undecided() {
    let project = project("sig A {}\n", "");
    for line in [
        "unset FOUR_LOOPS_ALLOY_JAR; four-loops check",
        "FOUR_LOOPS_ALLOY_JAR=/nonexistent/alloy6.jar four-loops check",
        "JAVA_HOME=/nonexistent four-loops check --fresh",
    ] {
        let run = project.shell(line);
        assert_eq!(run.code(), 3, "{line}:\n{}\n{}", run.stdout(), run.stderr());
    }
}

/// What is kept of a check is shared by every project and worktree, and names no place of the one that
/// it came from.
#[test]
fn a_second_worktree_reuses_the_verdicts_of_the_first() {
    let claims = "sig Shelf { holds: set Book }\nsig Book {}\nfact { no Shelf }\n";
    let (first, second) = (project(claims, ""), project(claims, ""));
    let (ran, cached) = (first.run(&["check"], ""), second.run(&["check"], ""));
    assert!(summary(&cached).ends_with(", cached"), "{}", cached.stdout());
    assert_eq!(findings(&ran), findings(&cached));
}

#[test]
fn claims_open_no_file_of_the_project() {
    let project = project("open loan\nsig Shelf {}\n", "");
    project.write("src/shelf/loan.als", "sig Loan {}\n");
    let run = project.run(&["check"], "");
    assert_eq!(run.code(), 1, "{}", run.stdout());
    let refused = |line: &str| line.starts_with("error: claim: src/shelf/CONCEPT.als");
    assert!(run.stdout().lines().any(refused), "{}", run.stdout());
}

#[test]
fn several_concepts_start_one_jvm() {
    let project = project("sig Shelf {}\n", "");
    for name in ["Reader", "Loan"] {
        project.concept(&name.to_lowercase(), &common::entry(name), Some(&format!("sig {name} {{}}\n")));
    }
    let java = CountedJava::new();
    let run = java.check(&project);
    assert_eq!((run.code(), java.starts()), (0, 1), "{}\n{}", run.stdout(), run.stderr());
}

#[test]
fn an_unchanged_project_starts_none() {
    let project = project("sig Shelf {}\n", "");
    let java = CountedJava::new();
    java.check(&project);
    let again = java.check(&project);
    assert_eq!((again.code(), java.starts()), (0, 1), "{}\n{}", again.stdout(), again.stderr());
    assert!(summary(&again).ends_with(", cached"), "{}", again.stdout());
}

/// The concepts are checked in the order of their folders: the first ends its JVM by four commands past
/// their deadline, the second does not parse, and the third is as it would be alone.
#[test]
fn claims_that_stop_the_solver_cost_no_other_concept_its_verdicts() {
    let heavy = "{ some a: A | a not in a.^r and #A = 40 and all b: A | some b.r } for 80 but 7 int\n";
    let project = project("sig Shelf { holds: set Book }\nsig Book {}\nfact { no Shelf }\n", HURRIED);
    let stories: String = ["One", "Two", "Three", "Four"].map(|name| format!("run {name} {heavy}")).concat();
    project.concept("a", &common::entry("A"), Some(&format!("sig A {{ r: set A }}\n{stories}")));
    project.concept("b", &common::entry("B"), Some("sig B { f: one Nope }\n"));
    let run = project.run(&["check"], "");
    let output = run.stdout();
    assert!(output.contains("note: claim: src/a/CONCEPT.als: undecided: "), "{output}");
    assert!(output.contains("error: claim: src/b/CONCEPT.als:1:"), "{output}");
    assert!(findings(&run).iter().any(|line| line.starts_with("not vacuous: Shelf: ")), "{output}");
}

/// The verdicts are kept by the text, not by its place.
#[test]
fn the_same_claims_in_two_folders_are_reported_each_under_its_own_path() {
    let claims = "sig A {}\nfact Some { some A }\nfact None { no A }\n";
    let project = project(claims, "");
    project.concept("rack", &common::entry("Rack"), Some(claims));
    let output = project.run(&["check"], "").stdout();
    for path in ["src/rack/CONCEPT.als", "src/shelf/CONCEPT.als"] {
        let of_path = |line: &&str| line.starts_with(&format!("error: claim: {path}: consistent: "));
        let line = output.lines().find(of_path).unwrap_or_else(|| panic!("{path}:\n{output}"));
        assert!(line.contains(&format!("{path}:2 some A")), "{line}");
        assert_eq!(line.matches("src/").count(), 3, "no other path: {line}");
    }
}
