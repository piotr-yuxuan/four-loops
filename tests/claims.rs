//! The claims of a concept, `CONCEPT.als`, checked by `four-loops check`: each file plants the
//! defect that Alloy must find, a contradiction, a vacuous signature, an idea declared twice, a
//! derivable field beside a free one, a subset signature that a fact fixes, a claim that breaks; a
//! sound file passes, and a failure that a larger scope refutes is not reported. Expectations come
//! from the meaning of each file; the form of a finding, the exit statuses and what the cache may
//! serve, from `docs/reference/`.

mod common;

use common::{Project, Run};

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

/// What a check finds of the claims, each finding from the name of its check on.
fn findings(run: &Run) -> Vec<String> {
    assert!([0, 1].contains(&run.code()), "the check did not run:\n{}\n{}", run.stdout(), run.stderr());
    let output = run.stdout();
    let of_claims = output.lines().filter_map(|line| line.strip_prefix("error: claim: src/shelf/CONCEPT.als: "));
    of_claims.map(str::to_owned).collect()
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

#[test]
fn a_module_with_variables_gets_consistency_and_assertions_only() {
    let project = project(
        "sig Node {}\nvar sig Active in Node {}\nfact Grow { always Active in Active' }\n\
         assert Kept { always all n: Active | after n in Active }\ncheck Kept for 3 but 4 steps\n",
        "",
    );
    let run = project.run(&["check"], "");
    assert_eq!(findings(&run), Vec::<String>::new());
    let summary = summary(&run);
    assert!(summary.starts_with("claims: 5 of 5 checks passed"), "consistent, three not applicable, Kept: {summary}");
}

/// With symbolic bounds off and partial-instance inference on, `Pending = Msg` would fix Pending
/// in every state.
#[test]
fn a_fact_of_the_first_state_does_not_fix_a_variable_relation_for_good() {
    let found = found(
        "abstract sig Msg {}\none sig M1, M2 extends Msg {}\nvar sig Pending in Msg {}\n\
         fact init { Pending = Msg }\nrun Drains { eventually no Pending } for 3\n\
         assert Stays { always some Pending }\ncheck Stays for 3\n",
    );
    assert!(!found.iter().any(|line| line.contains("asserted: Drains")), "the run has an instance: {found:#?}");
    assert!(found.iter().any(|line| line.starts_with("asserted: Stays: a counterexample exists")), "{found:#?}");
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

/// Alloy would end the comment at the carriage return, and obey the fact that a reader sees in the comment.
#[test]
fn claims_that_hold_a_carriage_return_alone_are_an_error_with_its_place() {
    let run = project("sig A {}\n// a note\rfact { no A }\n", "").run(&["check"], "");
    let output = run.stdout();
    assert_eq!((run.code(), summary(&run).as_str()), (1, "claims: not checked"), "{output}");
    let errors: Vec<&str> = output.lines().filter(|line| line.starts_with("error: ")).collect();
    assert_eq!(errors.len(), 1, "Alloy is not asked: {output}");
    assert!(errors[0].starts_with("error: claim: src/shelf/CONCEPT.als:2:10: "), "{output}");
    assert_eq!(found("sig A {}\r\n// a note\r\nsig B {}\r\n"), Vec::<String>::new(), "the ends of lines of Windows");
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

/// Runs `check --fresh` with none of the variables that name Alloy, after this shell line.
fn check_without_variables(project: &Project, before: &str) -> common::Run {
    let unset = "unset FOUR_LOOPS_ALLOY_JAR JAVA_HOME FOUR_LOOPS_ALLOY_NATIVE XDG_DATA_HOME";
    project.shell(&format!("{before} && {unset} && four-loops check --fresh"))
}

/// Makes a link in the user's data folder, as `make install` does.
const LINK: &str = "mkdir -p ~/.local/share/four-loops && cd ~/.local/share/four-loops && ln -s";

/// `docs/reference/environment.md`, *Where Alloy is looked for*: the links of `make install` serve where no
/// variable is set, each by itself.
#[test]
fn alloy_is_found_by_the_links_of_make_install() {
    let project = project("sig A {}\n", "");
    let linked = |link: &str| check_without_variables(&project, &format!("(unset CDPATH; {LINK} {link})"));
    // A Java stands on the PATH of the development shell, and is never taken.
    assert_eq!(project.shell("command -v java").code(), 0);
    for (link, missing) in
        [("/nonexistent natives", "FOUR_LOOPS_ALLOY_JAR"), ("\"${FOUR_LOOPS_ALLOY_JAR%/share/*}\" alloy", "JAVA_HOME")]
    {
        let run = linked(link);
        let output = run.stdout();
        assert_eq!(run.code(), 3, "{output}");
        assert!(output.contains(missing) && output.contains("`make install`"), "{output}");
    }
    let run = linked("\"$JAVA_HOME\" jdk");
    assert!(
        summary(&run).contains("with the jar's natives"),
        "the link of the solvers leads nowhere: {}",
        run.stdout()
    );
    assert_eq!(run.code(), 0);
    // XDG_DATA_HOME names the user's data folder.
    project.shell("mv ~/.local/share data");
    assert_eq!(check_without_variables(&project, "true").code(), 3);
    let moved = "unset FOUR_LOOPS_ALLOY_JAR JAVA_HOME; XDG_DATA_HOME=\"$PWD/data\" four-loops check --fresh";
    assert_eq!(project.shell(moved).code(), 0);
}

/// A variable that names what is not there is said, whatever the link would give.
#[test]
fn a_variable_comes_before_its_link() {
    let project = project("sig A {}\n", "");
    let links =
        format!("{LINK} \"${{FOUR_LOOPS_ALLOY_JAR%/share/*}}\" alloy && ln -s \"$JAVA_HOME\" jdk && mkdir natives");
    assert_eq!(project.shell(&links).code(), 0);
    for variable in ["FOUR_LOOPS_ALLOY_JAR", "JAVA_HOME", "FOUR_LOOPS_ALLOY_NATIVE"] {
        let run = project.shell(&format!("{variable}=/nonexistent four-loops check --fresh"));
        assert!(run.stdout().contains("/nonexistent"), "{variable}: {}", run.stdout());
        assert_eq!(run.code(), 3);
        let run = project.shell(&format!("{variable}= four-loops check --fresh"));
        assert_eq!(run.code(), 0, "{variable}, empty: {}", run.stdout());
    }
}

/// The verdicts that are kept follow the link to another Alloy, though its jar has the size and the time of the first.
#[test]
fn another_alloy_behind_the_link_misses_the_cache() {
    let project = project("sig A {}\n", "");
    let copies = "for copy in one two; do mkdir -p $copy/share/alloy && \\
                  cp -p \"$FOUR_LOOPS_ALLOY_JAR\" $copy/share/alloy/ || exit 1; done; mkdir -p data/four-loops";
    assert_eq!(project.shell(copies).code(), 0);
    let check = |copy: &str| {
        let link = format!("ln -sfn \"$PWD/{copy}\" data/four-loops/alloy && unset FOUR_LOOPS_ALLOY_JAR");
        let run = project.shell(&format!("{link} && XDG_DATA_HOME=\"$PWD/data\" four-loops check"));
        summary(&run).rsplit(", ").next().unwrap_or_default().to_owned()
    };
    assert_eq!([check("one"), check("one"), check("two")], ["ran", "cached", "ran"]);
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
