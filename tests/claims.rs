// SPDX-License-Identifier: EUPL-1.2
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

/// Claims whose command takes many seconds, longer than any deadline here.
const HEAVY: &str = "sig A { r: set A }\n\
                     run Heavy { some a: A | a not in a.^r and #A = 40 and all b: A | some b.r } for 80 but 7 int\n";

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

/// The line of a check of which Alloy gave no verdict, as `docs/reference/commands.md` gives it.
const NOT_CHECKED: &str = "claims: not checked: whether the sentences of each text hold together is not known";

/// Whether the verdicts are those of an earlier check: Alloy did not run, and took no time.
fn earlier(run: &Run) -> bool {
    summary(run).ends_with(" checks passed")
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

/// The facts named are those that conflict, and each is needed: the declarations and the other facts take no part.
#[test]
fn the_facts_that_take_no_part_in_a_contradiction_are_not_named() {
    let found = found(
        "sig Book {}\nsig Shelf { holds: set Book }\nfact Books { some Book }\n\
         fact Lent {\n  all b: Book | lone holds.b\n  some Shelf\n}\nfact None { no Shelf }\n",
    );
    assert_eq!(
        found,
        ["consistent: the claims: no instance satisfies every fact up to scope 5; with the declarations, these \
          conflict: src/shelf/CONCEPT.als:6 some Shelf; src/shelf/CONCEPT.als:8 no Shelf"]
    );
}

/// `util/ordering` holds a signature to the very scope, so that three days exist at scope 3 and not at 5. Four atoms exist
/// at 5 and not at 3. Neither scope alone tells that such a fact takes no part.
#[test]
fn a_fact_that_only_one_scope_refuses_takes_no_part_in_a_contradiction() {
    let week = "open util/ordering[Day]\nsig Day {}\nsig Book { due: one Day }\none sig Mon, Tue, Wed in Day {}\n\
                fact { some Book }\nfact { no Book }\nfact { Day = Mon + Tue + Wed }\n";
    let four = "sig Day {}\nsig Loan {}\nsig Shelf {}\nsig Book {}\n\
                fact { some Book }\nfact { no Book }\nfact { #Day = 4 }\n";
    for claims in [week, four] {
        assert_eq!(
            found(claims),
            ["consistent: the claims: no instance satisfies every fact up to scope 5; with the declarations, these \
              conflict: src/shelf/CONCEPT.als:5 some Book; src/shelf/CONCEPT.als:6 no Book"]
        );
    }
}

/// Alloy adds signatures of its own to claims that speak of the fields of one, `A$f`: they stand nowhere in the text.
#[test]
fn claims_that_speak_of_their_own_declarations_are_checked() {
    let found = found("sig A { f: set A }\nassert Loop { all a: A | a in a.f }\ncheck Loop\nrun Named { some A$f }\n");
    let [broken] = found.as_slice() else { panic!("Loop alone: {found:#?}") };
    assert!(broken.starts_with("2: Loop breaks"), "{broken}");
}

#[test]
fn declarations_that_allow_nothing_are_told_so() {
    assert_eq!(
        found("sig B {}\none sig A { f: one B } { no f }\nfact { lone B }\n"),
        ["consistent: the claims: no instance satisfies every fact up to scope 5; the declarations alone allow none"]
    );
}

/// Fourteen pigeons in thirteen holes: no search settles in time whether they fit. Twelve in eleven are settled within
/// three seconds on a quiet machine.
fn pigeons() -> String {
    let ones = |name: &str, count: usize| (0..count).map(|n| format!("{name}{n}")).collect::<Vec<_>>().join(", ");
    let (pigeons, holes) = (ones("P", 14), ones("H", 13));
    format!(
        "abstract sig Pigeon {{}}\none sig {pigeons} extends Pigeon {{}}\nabstract sig Hole {{}}\n\
         one sig {holes} extends Hole {{}}\none sig Loft {{ nests: Pigeon -> lone Hole }}\n\
         pred fit {{ (all p: Pigeon | one Loft.nests[p]) and (all h: Hole | lone Loft.nests.h) }}\n"
    )
}

/// The contradiction is seen at once; which facts make it asks whether the pigeons fit, which is not known in time.
#[test]
fn a_contradiction_stays_one_when_its_facts_are_not_found_in_time() {
    let claims = format!("{}sig A {{}}\nfact {{ some A }}\nfact {{ no A }}\nfact {{ fit }}\n", pigeons());
    let project = project(&claims, "\n[claims]\ntimeout = 3\n");
    let said = "consistent: the claims: no instance satisfies every fact up to scope 5; which facts conflict was not \
                found in time";
    for _ in 0..2 {
        let run = project.run(&["check"], "");
        assert_eq!(findings(&run), [said]);
        assert!(!earlier(&run), "a longer search may find them: {}", run.stdout());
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
    let functions = "sig A { f, g: set A }\nfun reach: A -> A { ^f }\nfun reachAgain: A -> A { f + f.^f }\n";
    let subsets = "sig Book {}\nsig Lent, Away, Lost in Book {}\nfact { Lent = Away }\n";
    for (claims, twice) in [(functions, "reach and reachAgain"), (subsets, "Lent and Away")] {
        let found = found(claims);
        let distinct: Vec<&String> = found.iter().filter(|line| line.starts_with("distinct:")).collect();
        let [distinct] = distinct.as_slice() else { panic!("{twice} alone: {found:#?}") };
        assert!(distinct.starts_with(&format!("distinct: {twice}: no instance tells them apart")), "{found:#?}");
        assert!(distinct.ends_with(": one idea is declared twice"), "{found:#?}");
    }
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

/// A book that is no longer lent has no reader either: `to` goes with `Lent`, which it does not fix, though each is
/// still held to the others.
#[test]
fn a_subset_signature_whose_atoms_must_have_a_field_is_not_derivable() {
    let lent = "sig Reader {}\nsig Book { by: set Reader }\nsig Lent in Book { to: one Reader }\n";
    assert_eq!(found(lent), Vec::<String>::new());
    let fixed = found(&format!("{lent}fact {{ Lent = by.Reader }}\n"));
    let [fixed] = fixed.as_slice() else { panic!("Lent alone: {fixed:#?}") };
    let says = "independent: Lent: fixed by the other declarations up to scope 5: make it a function, or loosen the \
                fact that fixes it";
    assert_eq!(fixed, says);
}

#[test]
fn a_claim_that_breaks_shows_its_counterexample_and_expect_turns_it_round() {
    let claims = "sig A { f: set A }\nassert Symmetric { f = ~f }\n";
    assert_eq!(found(&format!("{claims}check Symmetric for 3\n")), ["2: Symmetric breaks"]);
    assert_eq!(found(&format!("{claims}check Symmetric for 3 expect 1\n")), Vec::<String>::new());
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

/// It is no action: only a predicate with parameters is searched for values, or noted when Alloy cannot.
#[test]
fn a_predicate_without_parameters_is_left_alone() {
    let run = project("sig A {}\npred never { some A and no A }\n", "").run(&["check"], "");
    assert_eq!(run.code(), 0, "{}", run.stdout());
    assert!(!run.stdout().contains("never:"), "{}", run.stdout());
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
    assert!(lost.starts_with("2: asserted: Lost: ") && lost.contains("`check Lost`"), "{lost}");
}

#[test]
fn a_labelled_check_asks_its_assertion() {
    assert_eq!(found("sig A {}\nassert Kept { no none }\nlabelled: check Kept for 3\n"), Vec::<String>::new());
}

#[test]
fn a_command_past_its_deadline_is_undecided_and_never_cached() {
    let project = project(HEAVY, HURRIED);
    for _ in 0..2 {
        let run = project.run(&["check"], "");
        let output = run.stdout();
        assert_eq!(run.code(), 3, "{output}");
        assert!(output.lines().last().is_some_and(|line| line.starts_with("undecided: ")), "{output}");
        // `Heavy` passes the deadline; on a loaded machine the first command, which warms the
        // JVM up, may pass it first, and a consistency check that does stops the others.
        assert!(output.contains("undecided: a command passed its deadline of 1 s"), "{output}");
        assert!(!earlier(&run), "not from the cache:\n{output}");
    }
}

#[test]
fn a_subset_signature_whose_name_starts_like_the_keyword_is_still_checked() {
    assert_eq!(found("sig B {}\nsig signal in B {}\nsig/* a */sigma in B {}\n"), Vec::<String>::new());
}

#[test]
fn facts_that_need_more_atoms_than_the_scope_are_not_a_contradiction() {
    let run = project("sig A {}\nfact Four { #A = 4 }\n", "").run(&["check"], "");
    let output = run.stdout();
    assert_eq!(run.code(), 0, "scope 5 holds four atoms, and no command of the file asks for fewer:\n{output}");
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
    let check = || project.run(&["check"], "");
    let ran = |run: Run| summary(&run).contains(" checks passed in ") && summary(&run).ends_with(" ms");
    assert!(ran(check()));
    assert!(earlier(&check()), "an unchanged file starts no JVM");
    let fresh = summary(&project.run(&["check", "--fresh"], ""));
    assert!(fresh.contains(" ms, minisat with ") && fresh.contains(", Alloy 6.2"), "what a measure rests on: {fresh}");
    project.configure("\n[claims]\nscope = 4\n");
    assert!(ran(check()), "another scope is another question");
    project.concept("chest", &common::entry("Chest"), Some("sig B {}\n"));
    assert!(ran(check()), "Alloy ran for one of the two, whichever comes last");
}

/// `docs/reference/environment.md`: a solver that does not load today may load tomorrow, with nothing changed that the
/// cache knows of.
#[test]
fn the_verdicts_of_a_solver_in_place_of_another_are_not_kept() {
    let project = project("sig A {}\n", "\n[claims]\nsolver = \"nonsense\"\n");
    let note = "note: claim: the solver nonsense does not load here, so SAT4J runs instead";
    for _ in 0..2 {
        let run = project.run(&["check"], "");
        assert!(run.stdout().lines().any(|line| line == note), "{}", run.stdout());
        assert!(!earlier(&run), "{}", run.stdout());
    }
    project.configure("\n[claims]\nsolver = \"sat4j\"\n");
    project.run(&["check"], "");
    let asked = project.run(&["check"], "");
    assert!(!asked.stdout().contains("does not load") && earlier(&asked), "{}", asked.stdout());
}

/// Java makes an empty file in the user's temporary folder, whatever folder it is given for its own, and removes it when
/// it ends by itself.
#[test]
fn a_check_leaves_nothing_in_the_temporary_folder() {
    let project = project("sig A {}\n", "");
    let run = project.shell("mkdir passing && TMPDIR=\"$PWD/passing\" four-loops check >&2; ls -A passing");
    assert!(run.stderr().contains("claims: 3 of 3 checks passed"), "{}", run.stderr());
    assert_eq!(run.stdout(), "");
}

/// `docs/reference/environment.md`: each file of the folder of optimised solvers replaces the jar's own build. This one
/// is empty, and so does not load.
#[test]
fn a_solver_of_the_folder_runs_in_place_of_the_jars() {
    let project = project("sig A {}\n", "");
    let run = project.shell(
        "mkdir natives && : > natives/libminisat.so && FOUR_LOOPS_ALLOY_NATIVE=\"$PWD/natives\" four-loops check",
    );
    let note = "note: claim: the solver minisat does not load here, so SAT4J runs instead";
    assert!(run.stdout().lines().any(|line| line == note), "the jar's own ran: {}", run.stdout());
}

/// The case met on 22 December 2026: `since`, as a field, gave no more than Alloy's message.
#[test]
fn a_name_that_alloy_keeps_for_itself_is_named() {
    assert_eq!(
        found("sig Shelf {}\nsig Loan { since: one Shelf }\n"),
        ["2:12: `since` is a word that Alloy keeps for itself: choose another name. Alloy says: There are 1 possible \
          tokens that can appear here: }"]
    );
    // One that is not used as a name is left to Alloy's message.
    let missing = found("sig Shelf {\npred kept { some Shelf }\n");
    assert!(!missing[0].contains("keeps for itself"), "{missing:#?}");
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

#[test]
fn a_message_that_names_the_file_gives_its_path() {
    let found = found("sig A {}\nsig B, C in A { x: lone A }\n");
    let [one] = found.as_slice() else { panic!("one error: {found:#?}") };
    assert!(one.contains("Two overlapping signatures") && one.ends_with("filename=src/shelf/CONCEPT.als"), "{one}");
}

/// Alloy would end the comment at the carriage return, and obey the fact that a reader sees in the comment.
#[test]
fn claims_that_hold_a_carriage_return_alone_are_an_error_with_its_place() {
    let run = project("sig A {}\n// a note\rfact { no A }\n", "").run(&["check"], "");
    let output = run.stdout();
    assert_eq!((run.code(), summary(&run).as_str()), (1, NOT_CHECKED), "{output}");
    let errors: Vec<&str> = output.lines().filter(|line| line.starts_with("error: ")).collect();
    assert_eq!(errors.len(), 1, "Alloy is not asked: {output}");
    assert!(errors[0].starts_with("error: claim: src/shelf/CONCEPT.als:2:10: "), "{output}");
    assert_eq!(found("sig A {}\r\n// a note\r\nsig B {}\r\n"), Vec::<String>::new(), "the ends of lines of Windows");
}

#[test]
fn another_separator_of_lines_is_an_error_with_its_place() {
    for separator in ['\u{85}', '\u{2028}', '\u{2029}'] {
        let said = found(&format!("sig B {{}}\n// a note{separator}that goes on\nsig A {{ f: set B }}\n"));
        let code = u32::from(separator);
        let expected =
            format!("2:10: the character U+{code:04X}, where Alloy ends the line: write a newline, or remove it");
        assert_eq!(said, [expected]);
    }
}

/// `private` comes before what the independence check adds to its copy of the claims.
#[test]
fn a_private_declaration_is_checked_like_any_other() {
    let claims = "sig B {}\nsig A { private f: set B, private disj g, h: set B }\nlone private sig C in A {}\n";
    assert_eq!(found(claims), Vec::<String>::new());
    let derived = found("sig B {}\nsig A { private f: set B, g: set B }\nfact { f = g }\n");
    assert!(derived.iter().any(|line| line.starts_with("independent: A.f: fixed by the other declarations")));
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

/// `docs/reference/environment.md`: a jar of something else is said once, in a line, whatever the number of concepts.
#[test]
fn a_jar_that_is_not_alloy_is_said_once() {
    let project = project("sig A {}\n", "");
    project.concept("rack", &common::entry("Rack"), Some("sig A {}\n"));
    let run = project.shell(
        "\"$JAVA_HOME/bin/jar\" cf other.jar README.md && FOUR_LOOPS_ALLOY_JAR=\"$PWD/other.jar\" four-loops check",
    );
    assert_eq!(run.code(), 3, "{}", run.stdout());
    let of_claims = run.stdout().lines().filter(|line| line.contains("claim: ")).map(str::to_owned).collect::<Vec<_>>();
    let [said] = of_claims.as_slice() else { panic!("one line: {}", run.stdout()) };
    assert!(said.starts_with("note: claim: undecided: ") && said.contains("other.jar"), "{said}");
    assert!(run.stdout().lines().count() < 10, "javac's output is not quoted whole: {}", run.stdout());
}

/// `f` and `g` are one relation, which scope 3 cannot refute and which 80 atoms take too long to settle.
#[test]
fn a_pair_whose_confirming_run_passes_its_deadline_is_undecided() {
    let claims = "sig A { r: set A }\nfun f: A -> A { ^r }\nfun g: A -> A { r.*r }\n";
    let run = project(claims, &format!("{HURRIED}confirm_scope = 80\n")).run(&["check"], "");
    let output = run.stdout();
    assert_eq!(run.code(), 3, "{output}");
    assert!(output.contains("undecided: a command passed its deadline of 1 s"), "{output}");
    assert!(!output.contains("one idea is declared twice"), "scope 80 was never decided:\n{output}");
}

#[test]
fn a_java_that_stops_is_quoted() {
    let project = project("sig Shelf {}\n", "");
    let java = "echo 'main INFO starting' >&2\necho 'Error: no room' >&2\nexit 1";
    let run = with_programs(&project, java, "exec \"$JAVAC\" \"$@\"", "four-loops check --fresh");
    assert_eq!(run.code(), 3, "{}", run.stdout());
    let undecided = "note: claim: src/shelf/CONCEPT.als: undecided: ";
    let note = run.stdout().lines().find_map(|line| line.strip_prefix(undecided).map(str::to_owned));
    let note = note.unwrap_or_else(|| panic!("{}", run.stdout()));
    assert!(note.contains("Error: no room") && !note.contains("INFO"), "{note}");
}

/// `docs/reference/environment.md`: what the `javac` of JDK 11, then that of JDK 8, says of the runner.
#[test]
fn a_jdk_that_is_too_old_is_named_beside_the_jar() {
    let project = project("sig A {}\n", "");
    for (said, first) in [
        ("error: release version 17 not supported", "release version 17 not supported"),
        ("javac: invalid flag: --release", "javac: invalid flag: --release"),
    ] {
        let javac = format!("echo '{said}\nUsage: javac <options> <source files>' >&2; exit 2");
        let line = "FOUR_LOOPS_CACHE=\"$PWD/cache\" four-loops check; echo \"$PWD/jdk $FOUR_LOOPS_ALLOY_JAR\"";
        let lines = with_programs(&project, "exit 1", &javac, line).lines(0);
        let (jdk, jar) = lines.last().unwrap().split_once(' ').unwrap();
        let expected = format!(
            "note: claim: undecided: {jdk}/bin/javac cannot compile the runner against {jar}; four-loops needs a JDK \
             17 or later and the jar of Alloy 6.2: {first}"
        );
        assert!(lines.contains(&expected), "{lines:#?}");
    }
}

/// Puts these two programs in the project's `jdk/`, in place of Java's own, which `JAVA` and `JAVAC` then name, and runs
/// this shell line.
fn with_programs(project: &Project, java: &str, javac: &str, line: &str) -> Run {
    project.write("jdk/bin/java", &format!("#!/bin/sh\n{java}\n"));
    project.write("jdk/bin/javac", &format!("#!/bin/sh\n{javac}\n"));
    project.shell(&format!(
        "chmod +x jdk/bin/* && export JAVA=\"$JAVA_HOME/bin/java\" JAVAC=\"$JAVA_HOME/bin/javac\" \
         JAVA_HOME=\"$PWD/jdk\" && {line}"
    ))
}

/// `docs/reference/commands.md`: a check writes nothing in the tree, not even when Java crashes. Nor does Alloy unpack
/// for each start the solvers that four-loops never asks.
#[test]
fn a_java_that_crashes_leaves_nothing_behind() {
    let project = project(HEAVY, "");
    let java = "for word; do case $word in -Djava.io.tmpdir=*) folder=${word#*=};; esac; done
                (sleep 2; find \"$folder\" -type f -size +1000k > large; kill -SEGV $$) &
                exec \"$JAVA\" \"$@\"";
    let run = with_programs(&project, java, "exec \"$JAVAC\" \"$@\"", "four-loops check --fresh");
    assert_eq!(run.code(), 3, "{}", run.stdout());
    assert_eq!(project.read("large"), "", "files of more than a megabyte");
    assert_eq!(project.shell("ls | grep hs_err").stdout(), "");
}

/// Each compiles the runner, and is not told until both have: one puts it in place, and the other finds it there.
#[test]
fn two_first_checks_at_once_leave_one_runner() {
    let project = project("sig A {}\n", "");
    let javac = "\"$JAVAC\" \"$@\" && touch compiled.$$
                 for turn in $(seq 200); do [ $(ls compiled.* | wc -l) = 2 ] && exit; sleep 0.1; done; exit 1";
    let line = "export FOUR_LOOPS_CACHE=\"$PWD/cache\"; four-loops check > other & four-loops check && wait $!";
    let run = with_programs(&project, "exec \"$JAVA\" \"$@\"", javac, line);
    assert_eq!(run.code(), 0, "{}\n{}", run.stdout(), project.read("other"));
    let kept = project.shell("ls -A cache").stdout();
    let kept: Vec<&str> = kept.lines().map(|name| name.split('-').next().unwrap()).collect();
    assert_eq!(kept, ["report", "runner"]);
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

/// `docs/reference/environment.md`, *Where Alloy is looked for*: a project's shell may move `XDG_DATA_HOME` into the
/// project, while `make install` made the links at home.
#[test]
fn alloy_is_found_at_home_when_the_data_folder_has_none() {
    let project = project("sig A {}\n", "");
    let check = "unset FOUR_LOOPS_ALLOY_JAR JAVA_HOME; XDG_DATA_HOME=\"$PWD/data\" four-loops check --fresh";
    let run = project.shell(check);
    let output = run.stdout();
    assert_eq!(run.code(), 3, "{output}");
    let root = project.root().display();
    let looked = format!("in {root}/data/four-loops or in {root}/.home/.local/share/four-loops");
    assert!(output.contains(&looked), "each folder that was looked in is named: {output}");

    let links = format!("{LINK} \"${{FOUR_LOOPS_ALLOY_JAR%/share/*}}\" alloy && ln -s \"$JAVA_HOME\" jdk");
    assert_eq!(project.shell(&links).code(), 0);
    let run = project.shell(check);
    assert_eq!(run.code(), 0, "{}", run.stdout());
    // The link of the data folder comes first, and only one that leads somewhere counts.
    project.write("data/four-loops/alloy/share/alloy/alloy6.jar", "no jar");
    assert_ne!(project.shell(check).code(), 0);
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
        earlier(&run)
    };
    assert_eq!([check("one"), check("one"), check("two")], [false, true, false]);
}

/// What is kept of a check is shared by every project and worktree, and names no place of the one that
/// it came from.
#[test]
fn a_second_worktree_reuses_the_verdicts_of_the_first() {
    let claims = "sig Shelf { holds: set Book }\nsig Book {}\nfact { no Shelf }\n";
    let (first, second) = (project(claims, ""), project(claims, ""));
    let (ran, kept) = (first.run(&["check"], ""), second.run(&["check"], ""));
    assert!(!earlier(&ran) && earlier(&kept), "{}", kept.stdout());
    assert_eq!(findings(&ran), findings(&kept));
}

#[test]
fn claims_open_no_file_of_the_project() {
    for (claims, place, module) in [
        ("open loan\nsig Shelf {}\n", "1:1", "loan"),
        ("module src/shelf\nopen util/ordering[Shelf] as o\n  open src/loan as l\nsig Shelf {}\n", "3:3", "src/loan"),
        ("open util/ordering[Shelf]\nopen loan/ordering[Shelf]\nsig Shelf {}\n", "2:1", "loan/ordering"),
    ] {
        let project = project(claims, "");
        project.write("src/shelf/loan.als", "sig Loan {}\n");
        let said = format!(
            "{place}: claims open no module but those of Alloy's own library, and `{module}` is not one of them"
        );
        assert_eq!(findings(&project.run(&["check"], "")), [said]);
    }
}

/// A line `module` with a path tells Alloy how far above the claims to look for what they open: here, from the root of
/// the disk. Alloy's names hold no dot, and so neither can the folders on the way.
#[test]
fn claims_open_no_file_elsewhere_on_the_disk() {
    // On macOS `/tmp` leads to `/private/tmp`, and `private` is a keyword of Alloy: the claims open the link, and Alloy
    // tells where it leads.
    let folder = tempfile::Builder::new().prefix("claims").tempdir_in("/tmp").unwrap();
    std::fs::write(folder.path().join("thing.als"), "sig Thing {}\n").unwrap();
    let thing = folder.path().join("thing");
    let opened = thing.to_str().unwrap().trim_start_matches('/');
    let run =
        project(&format!("module {}\nopen {opened}\nsig Shelf {{}}\n", ["up"; 20].join("/")), "").run(&["check"], "");
    let output = run.stdout();
    assert_eq!((run.code(), summary(&run).as_str()), (1, NOT_CHECKED), "{output}");
    let refused = format!(
        "error: claim: src/shelf/CONCEPT.als: claims open no file but those of Alloy's own library, and not {}",
        thing.with_extension("als").canonicalize().unwrap().display()
    );
    assert!(output.lines().any(|line| line == refused), "{output}");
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

/// The line on the claims is about those of all the concepts: the checks that passed, among all, and Alloy's time.
#[test]
fn the_line_on_the_claims_adds_up_every_concept() {
    let project = project("sig Shelf {}\n", "");
    let counts = || {
        let line = summary(&project.run(&["check"], ""));
        let numbers = line.split(' ').filter_map(|word| word.parse::<usize>().ok()).collect::<Vec<_>>();
        let [passed, checks, milliseconds] = numbers[..] else { panic!("three numbers: {line}") };
        assert!(milliseconds > 0, "{line}");
        (passed, checks)
    };
    let (passed, checks) = counts();
    assert!(checks > 0 && passed == checks, "{passed} of {checks}");
    project.concept("loan", &common::entry("Loan"), Some("sig Loan {}\nassert Kept { some Loan }\ncheck Kept\n"));
    let (passed, of_both) = counts();
    assert!(of_both > checks + 1 && passed == of_both - 1, "{passed} of {of_both}, one of which breaks");
}

#[test]
fn an_unchanged_project_starts_none() {
    let project = project("sig Shelf {}\n", "");
    let java = CountedJava::new();
    java.check(&project);
    let again = java.check(&project);
    assert_eq!((again.code(), java.starts()), (0, 1), "{}\n{}", again.stdout(), again.stderr());
    assert!(earlier(&again), "{}", again.stdout());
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

/// The entry and the claims of *Order* that the reference gives as its examples, some of the claims' text replaced.
fn order_with(from: &str, to: &str) -> Project {
    common::alloy();
    let entry = common::block(include_str!("../docs/reference/entry.md"), "markdown");
    let claims = common::block(include_str!("../docs/reference/claims.md"), "alloy");
    assert!(claims.contains(from), "the example holds {from:?}");
    let project = Project::new();
    project.configure("");
    project.concept("order", entry, Some(&claims.replacen(from, to, 1)));
    project
}

/// *Order* that may be paid twice, which breaks `PaidOnce` alone.
fn order_paid_twice() -> Project {
    order_with(" and no pre.payment[o]", "")
}

/// The lines of a check on the claims, which ends with this status.
fn told(project: &Project, status: i32) -> Vec<String> {
    let lines = project.run(&["check"], "").lines(status).into_iter();
    let of_claims = |line: &String| line.contains(": claim: ") || line.starts_with("  ");
    lines.filter(of_claims).collect()
}

#[test]
fn a_claim_whose_sentence_left_the_entry_is_an_error() {
    assert_eq!(told(&order_with("", ""), 0), Vec::<String>::new());
    let project = order_with("\"An order is paid once.\"", "\"An order is paid only once.\"");
    assert_eq!(
        told(&project, 1),
        ["error: claim: src/order/CONCEPT.als:23: PaidOnce states \"An order is paid only once.\", which \
          src/order/CONCEPT.md does not hold: the claims and the entry have drifted apart"]
    );
}

#[test]
fn layout_and_marks_do_not_change_a_sentence() {
    let project = order_with("-- \"An order is paid once.\"", "-- \"An order\n--   is paid once.\"");
    let entry = project.read("src/order/CONCEPT.md");
    project.write("src/order/CONCEPT.md", &entry.replace("An order is paid once.", "An *order* is paid\n`once`."));
    assert_eq!(told(&project, 0), Vec::<String>::new());
}

#[test]
fn a_check_that_quotes_nothing_gets_a_note_and_a_run_none() {
    let project = order_with("-- \"An order is paid once.\"", "-- An order is paid once.");
    let note = "note: claim: src/order/CONCEPT.als:23: PaidOnce quotes no sentence: quote, in the comment above it, \
                the one that it states";
    assert_eq!(told(&project, 0), [note]);
    let story = "-- \"After an order is placed and paid for, whoever asks later is told what was paid for it\"";
    assert_eq!(told(&order_with(story, ""), 0), Vec::<String>::new());
}

/// The owner chose another sentence, and an agent wrote it in the proposal of the entry alone.
#[test]
fn a_sentence_that_only_the_proposal_changes_is_a_note() {
    let project = order_with("", "");
    let entry = project.read("src/order/CONCEPT.md").replace("An order is paid once.", "An order may be paid twice.");
    project.write("src/order/CONCEPT.proposed.md", &entry);
    assert_eq!(
        told(&project, 0),
        ["note: claim: src/order/CONCEPT.als:23: PaidOnce states \"An order is paid once.\", which \
          src/order/CONCEPT.proposed.md changes: state the new sentence in CONCEPT.proposed.als"]
    );
}

#[test]
fn the_claims_are_checked_as_proposed() {
    let project = order_with("", "");
    let claims = project.read("src/order/CONCEPT.als");
    project.write("src/order/CONCEPT.proposed.als", &claims.replace(" and no pre.payment[o]", ""));
    let broken = "error: claim: src/order/CONCEPT.proposed.als:23: PaidOnce breaks: \"An order is paid once.\"";
    assert_eq!(told(&project, 1)[0], broken);
    project.write("src/order/CONCEPT.als", &claims.replace(" and no pre.payment[o]", ""));
    project.write("src/order/CONCEPT.proposed.als", &claims);
    assert_eq!(told(&project, 0), Vec::<String>::new());
}

/// The slip of the reference: its claims, added to those of *Order*, pass.
#[test]
fn what_alloy_warns_of_is_a_note() {
    let page = include_str!("../docs/reference/claims.md");
    let (_, slip) = page.rsplit_once("```alloy\n").unwrap();
    let (slip, _) = slip.split_once("```").unwrap();
    let project = order_with("", "");
    project.write("src/order/CONCEPT.als", &format!("{}\n{slip}", project.read("src/order/CONCEPT.als")));
    for _ in 0..2 {
        let notes: Vec<String> =
            told(&project, 0).into_iter().filter(|line| !line.contains("quotes no sentence")).collect();
        let [warned] = notes.as_slice() else { panic!("one warning, from the cache as from Alloy: {notes:#?}") };
        assert!(page.contains(&format!("```console\n{warned}\n```")), "{warned}");
    }
}

/// The solver chooses the atoms; the lines are those of the reference all the same.
#[test]
fn a_broken_claim_is_told_with_its_case_and_the_command_that_asks_it() {
    let lines = told(&order_paid_twice(), 1);
    assert_eq!(lines[0], "error: claim: src/order/CONCEPT.als:23: PaidOnce breaks: \"An order is paid once.\"");
    assert!(lines[1].starts_with("  pre = State$") && lines[1].contains(", o = Order$"), "{lines:#?}");
    assert!(lines[2].starts_with("  State$") && lines[2].contains(": placed Order$"), "{lines:#?}");
    assert_eq!(lines.last().unwrap(), "  four-loops question ask <id> --claim order.PaidOnce");
}

/// Each claim names one moment, and breaks on another, which no variable names and to which no field leads.
#[test]
fn a_case_shows_the_moment_that_breaks_the_claim_though_none_names_it() {
    // The lines of the moments, for a claim on what is done.
    let moments = |opened: &str, claim: &str| {
        let claims = format!(
            "{opened}sig Order {{}}\nsig State {{ done: set Order }}\nassert Kept {{ {claim} }}\ncheck Kept for 3\n"
        );
        let lines = told(&project(&claims, ""), 1);
        let (_, run) = lines.iter().find_map(|line| line.strip_prefix("  s = ")?.split_once(", r = ")).unwrap();
        let moments = lines.iter().filter(|line| line.starts_with("  State$"));
        moments.map(|line| line.contains(run)).collect::<Vec<bool>>()
    };
    // What is done stays done: it breaks on the moment after `s`, which only the library's `next` gives. An order
    // holds as many moments as the scope.
    let stays = moments("open util/ordering[State]\n", "all s: State - last, r: s.done | r in s.next.done");
    assert_eq!((stays.len(), stays[0]), (3, true), "the moment of the claim comes first");
    assert!(stays.contains(&false), "the moment at which the run is no longer done");
    // A run is done at one moment only.
    let once = moments("", "all s: State, r: s.done | lone done.r");
    assert!(once.iter().filter(|done| **done).count() > 1, "both moments at which the run is done: {once:?}");
}

#[test]
fn what_has_no_case_or_no_name_is_told_so() {
    for (written, scope) in [
        ("", "for 3"),
        ("for 2", "for 2"),
        ("for 2 but exactly 1 A", "for 2 but exactly 1 A"),
        ("for 1 A expect 1", "for 1 A"),
    ] {
        assert_eq!(
            told(&project(&format!("sig A {{}}\nrun Kept {{ some none }} {written}\n"), ""), 1),
            [
                "error: claim: src/shelf/CONCEPT.als:2: Kept breaks".to_owned(),
                format!("  nothing satisfies it at its scope, `{scope}`"),
                "  raise the scope, to at least one atom for each moment that it names, or mend the action that forbids \
                 one of its steps"
                    .into(),
                "  to ask the owner instead, write the case and its two endings in case.toml: four-loops question ask \
                 <id> --claim shelf.Kept < case.toml"
                    .into(),
            ]
        );
    }
    let project = project("sig A {}\ncheck { some A }\n", "");
    let unnamed = told(&project, 1);
    assert!(unnamed.contains(&"error: claim: src/shelf/CONCEPT.als:2: a `check` without a name breaks".to_owned()));
    let last = "  name it, as `check <name> { ... }`, to put it to the owner as a question";
    assert_eq!(unnamed.last().unwrap(), last);
    // Neither these words nor Alloy's own label are a name to ask by.
    for label in ["a `check` without a name", "check$1"] {
        let ask = project.run(&["question", "ask", "why", "--claim", &format!("shelf.{label}")], "");
        assert_eq!(ask.code(), 2, "{label}: {}{}", ask.stdout(), ask.stderr());
    }
}

/// The story of the reference, at a scope that is too small for its three moments: the case that the solver could
/// not give is the asker's to tell, in the file that the printed command names.
#[test]
fn a_story_that_nothing_satisfies_is_asked_with_the_case_of_its_asker() {
    let project = order_with("} for 4", "} for 2");
    let lines = told(&project, 1);
    let page = include_str!("../docs/reference/claims.md");
    assert!(page.contains(&format!("```console\n{}\n```", lines.join("\n"))), "the page shows {lines:#?}");
    let (_, command) = lines.last().unwrap().split_once("in case.toml: ").unwrap();
    let command = command.replace("<id>", "story");
    let case = "case = \"A run fails at noon, and Ann asks at one.\"\n";
    let endings =
        "[[ending]]\nhappens = \"She is told that it failed.\"\n[[ending]]\nhappens = \"She is told nothing.\"\n";
    project.write("case.toml", case);
    let refused = project.shell(&command);
    assert_eq!(refused.code(), 1, "{}", refused.stdout());
    assert!(refused.stderr().contains("two endings"), "{}", refused.stderr());
    project.write("case.toml", &format!("{case}{endings}"));
    project.shell(&command).lines(0);
    let question: toml::Table = project.read(".four-loops/questions/story.toml").parse().unwrap();
    assert_eq!(question["from"].as_str(), Some("claim Story"));
    assert_eq!(question["case"].as_str(), Some("A run fails at noon, and Ann asks at one."));
    assert_eq!(question["ending"][1]["happens"].as_str(), Some("She is told nothing."));
    assert!(told(&project, 0)[0].starts_with("awaiting the owner: claim: "), "asked");
}

#[test]
fn a_counterexample_that_was_expected_and_not_found_is_told_so() {
    let lines = told(&order_with("check PaidOnce for 4", "check PaidOnce for 4 expect 1"), 1);
    let page = include_str!("../docs/reference/claims.md");
    assert!(page.contains(&format!("```console\n{}\n```", lines.join("\n"))), "the page shows {lines:#?}");
}

#[test]
fn a_broken_claim_is_asked_as_a_question() {
    let project = order_paid_twice();
    let case = told(&project, 1);
    let asked = project.run(&["question", "ask", "order-paid-once", "--claim", "Order.PaidOnce"], "");
    asked.lines(0);
    let question: toml::Table = project.read(".four-loops/questions/order-paid-once.toml").parse().unwrap();
    assert_eq!((question["about"].as_str(), question["from"].as_str()), (Some("Order"), Some("claim PaidOnce")));
    let told: Vec<&str> = case[1..case.len() - 1].iter().map(|line| line.trim_start()).collect();
    assert_eq!(
        question["case"].as_str().unwrap().split("\n\n").collect::<Vec<_>>(),
        [vec!["PaidOnce breaks: \"An order is paid once.\""], told].concat()
    );
    let endings = question["ending"].as_array().unwrap().iter().map(|ending| ending["happens"].as_str().unwrap());
    assert_eq!(
        endings.collect::<Vec<_>>(),
        [
            "This cannot happen: the sentence stands, and the claims lack what forbids it.",
            "This can happen: the sentence says too much."
        ]
    );
}

/// The command that the check prints names the concept by its folder, whatever its title.
#[test]
fn the_command_that_asks_works_as_it_is_printed() {
    common::alloy();
    let project = Project::new();
    project.configure("");
    project.concept(
        "photos/album",
        &common::entry("Photo album"),
        Some("sig A {}\nassert Kept { some A }\ncheck Kept\n"),
    );
    let told = told(&project, 1);
    let command = told.iter().find_map(|line| line.trim_start().strip_prefix("four-loops question ask <id> ")).unwrap();
    assert_eq!(command, "--claim album.Kept");
    let run = project.shell(&format!("four-loops question ask kept {command} < /dev/null"));
    assert_eq!(run.code(), 0, "{}", run.stderr());
    assert!(project.read(".four-loops/questions/kept.toml").contains("about = \"Photo album\""));
}

/// Two folders of one last part, and a title that is the last part of another folder: the command that the check
/// prints names the concept whose claim breaks, and no name chooses one of two in silence.
#[test]
fn a_claim_is_asked_of_the_concept_that_it_breaks_in() {
    common::alloy();
    let project = Project::new();
    project.configure("");
    let [holds, breaks] =
        ["one sig A {}", "sig A {}"].map(|sig| format!("{sig}\nassert Kept {{ some A }}\ncheck Kept\n"));
    let concepts = [
        ("a/run", "Alpha", &holds),
        ("b/run", "Beta", &breaks),
        ("c", "Walk", &holds),
        ("d/walk", "Delta", &breaks),
        ("e/my shelf", "Epsilon", &breaks),
    ];
    for (folder, title, claims) in concepts {
        project.concept(folder, &common::entry(title), Some(claims));
    }
    let told = told(&project, 1);
    let commands = told.iter().filter_map(|line| line.trim_start().strip_prefix("four-loops question ask <id> "));
    let commands: Vec<&str> = commands.collect();
    assert_eq!(commands, ["--claim src/b/run.Kept", "--claim src/d/walk.Kept", "--claim 'my shelf.Kept'"]);
    for (command, title) in commands.iter().zip(["Beta", "Delta", "Epsilon"]) {
        let run = project.shell(&format!("four-loops question ask of-{title} {command} < /dev/null"));
        assert_eq!(run.code(), 0, "{}", run.stderr());
        let question = project.read(&format!(".four-loops/questions/of-{title}.toml"));
        assert!(question.contains(&format!("about = \"{title}\"")), "{question}");
    }
    let refused = project.run(&["question", "ask", "why", "--claim", "run.Kept"], "");
    assert_eq!(refused.code(), 2, "{}", refused.stdout());
    assert!(refused.stderr().contains("src/a/run, src/b/run"), "{}", refused.stderr());
    let refused = project.at_terminal(&["decline", "run"], "", &[]);
    assert_eq!(refused.code(), 2, "{}", refused.stdout());
    assert!(refused.stdout().contains("src/a/run, src/b/run"), "{}", refused.stdout());
}

/// The case told as a story, with endings of its own, takes the place of what four-loops knows.
#[test]
fn the_story_of_the_asker_takes_the_place_of_the_counterexample() {
    let project = order_paid_twice();
    let story = "case = \"The laptop wakes at one.\"\n[[ending]]\nhappens = \"Interrupted.\"\n[[ending]]\nhappens = \"Done.\"\n";
    let ask = |input: &str| project.run(&["question", "ask", "woken", "--claim", "src/order.PaidOnce"], input);
    let refused = ask(&format!("about = \"Shelf\"\n{story}"));
    assert_eq!(refused.code(), 1, "{}", refused.stdout());
    assert!(refused.stderr().contains("`about`"), "{}", refused.stderr());
    ask(story).lines(0);
    let question: toml::Table = project.read(".four-loops/questions/woken.toml").parse().unwrap();
    assert_eq!(question["case"].as_str(), Some("The laptop wakes at one."));
    assert_eq!(question["ending"][1]["happens"].as_str(), Some("Done."));
    assert_eq!(question["from"].as_str(), Some("claim PaidOnce"));
}

#[test]
fn a_claim_that_does_not_break_is_not_asked() {
    let project = order_with("", "");
    let ask = |claim: &str| project.run(&["question", "ask", "why", "--claim", claim], "");
    for (claim, status) in [("order.PaidOnce", 1), ("order.PaidTwice", 2), ("walk.PaidOnce", 2), ("PaidOnce", 2)] {
        assert_eq!(ask(claim).code(), status, "{claim}: {}", ask(claim).stderr());
    }
    assert!(!project.root().join(".four-loops/questions").exists());
}

/// It breaks when any of its checks does, such as the larger of two scopes.
#[test]
fn a_claim_checked_at_two_scopes_is_asked_when_it_breaks_at_one() {
    let project = project("sig A {}\nassert Few { lone A }\ncheck Few for 1\ncheck Few for 3\n", "");
    project.run(&["question", "ask", "few", "--claim", "shelf.Few"], "").lines(0);
    assert!(project.read(".four-loops/questions/few.toml").contains("Few breaks"));
}

/// Whichever comes first, the one that passes its deadline or the one that holds.
#[test]
fn a_claim_has_no_verdict_while_one_of_its_commands_has_none() {
    // The formula of `HEAVY`, denied.
    let late = "no a: A | a not in a.^r and #A = 40 and all b: A | some b.r";
    let claims = |few: &str, scopes: &[u32]| {
        let checks: String = scopes.iter().map(|scope| format!("check Few for {scope} but 7 int\n")).collect();
        format!("sig A {{ r: set A }}\nassert Few {{ {few} }}\n{checks}")
    };
    for scopes in [[80, 3], [3, 80]] {
        // The claim breaks first, without a hurry: on a busy machine even an instance of the facts takes a second.
        let project = project(&claims("lone A", &[3]), "");
        project.run(&["check"], "").lines(1);
        project.configure(HURRIED);
        project.write("src/shelf/CONCEPT.als", &claims(late, &scopes));
        project.run(&["check"], "").lines(3);
        assert_eq!(project.whats(), ["claim broken"], "it does not hold again: {scopes:?}");
        let ask = project.run(&["question", "ask", "few", "--claim", "shelf.Few"], "");
        assert_eq!(ask.code(), 1, "{scopes:?}");
        assert!(ask.stderr().contains("nobody knows whether shelf.Few breaks"), "{scopes:?}: {}", ask.stderr());
    }
}

/// Each file stops the check before its claims, whose names say nothing yet: the refusal gives the reason.
#[test]
fn a_claim_that_was_not_tried_is_refused_with_the_reason() {
    let broken = "assert Kept { some A }\ncheck Kept\n";
    for (claims, reason) in [
        ("sig A {}\nfact { after some A }\n", "static: `after`: claims know no time"),
        ("sig A {}\nfact { some A }\nfact { no A }\n", "consistent: the claims: no instance satisfies every fact"),
        ("sig A {}\n// a note\rfact { no A }\n", "src/shelf/CONCEPT.als:2:10: a carriage return alone"),
    ] {
        let project = project(&format!("{claims}{broken}"), "");
        let ask = project.run(&["question", "ask", "why", "--claim", "shelf.Kept"], "");
        assert_eq!(ask.code(), 1, "{claims:?}: {}", ask.stderr());
        assert!(ask.stderr().contains(reason), "{claims:?}: {}", ask.stderr());
        assert!(!project.root().join(".four-loops/questions").exists(), "{claims:?}");
    }
}

/// While its question is open, a claim that breaks awaits the owner, who is asked once.
#[test]
fn a_broken_claim_fails_until_its_question_is_open() {
    let project = order_paid_twice();
    assert_eq!(project.at_terminal(&["accept"], "", &["yes"]).code(), 0);
    let other = common::QUESTION.replace("two readers", "claim PaidOnce");
    project.run(&["question", "ask", "of-another-concept"], &other).lines(0);
    told(&project, 1);
    project.run(&["question", "withdraw", "of-another-concept"], "").lines(0);
    project.run(&["question", "ask", "order-paid-once", "--claim", "order.PaidOnce"], "").lines(0);
    let broken = "awaiting the owner: claim: src/order/CONCEPT.als:23: PaidOnce breaks: \"An order is paid once.\", asked in \
                  order-paid-once";
    assert_eq!(told(&project, 0), [broken]);
    let last = project.check(0).pop().unwrap();
    assert!(
        last.starts_with("passed; 1 awaits the owner: ") && last.contains("question answer order-paid-once"),
        "{last}"
    );
    // The owner is told that the claim breaks all the same.
    project.write(
        "src/order/CONCEPT.proposed.md",
        &project.read("src/order/CONCEPT.md").replace("What somebody", "All that somebody"),
    );
    let screen = project.at_terminal(&["accept"], "", &[""]).stdout();
    let broken = "With the proposal, its sentences may not all hold together (PaidOnce): ";
    assert!(screen.contains(broken), "{screen}");
}

/// A question names its concept as a command does, by its folder too, which stays when the title changes.
#[test]
fn a_broken_claim_awaits_the_owner_however_its_question_names_the_concept() {
    for about in ["src/order", "Order"] {
        let project = order_paid_twice();
        let asked = common::QUESTION.replace("two readers", "claim PaidOnce").replace("Shelf", about);
        project.run(&["question", "ask", "order-paid-once"], &asked).lines(0);
        for title in ["# Order\n", "# Session\n"] {
            project.write("src/order/CONCEPT.md", &project.read("src/order/CONCEPT.md").replace("# Order\n", title));
            assert!(told(&project, 0)[0].ends_with(", asked in order-paid-once"), "{about}, {title}");
        }
    }
}

#[test]
fn a_broken_claim_fails_again_once_its_question_is_answered() {
    let project = order_paid_twice();
    let ask = |id: &str| project.run(&["question", "ask", id, "--claim", "order.PaidOnce"], "").lines(0);
    ask("order-paid-once");
    told(&project, 0);
    let answered = project.at_terminal(&["question", "answer", "order-paid-once"], "", &["1"]);
    assert_eq!(answered.code(), 0, "{}", answered.stdout());
    assert!(answered.stdout().contains("an agent mends the claims"), "{}", answered.stdout());
    assert!(told(&project, 1)[0].starts_with("error: claim: "), "answered");
    ask("again");
    told(&project, 0);
    project.run(&["question", "withdraw", "again"], "").lines(0);
    assert!(told(&project, 1)[0].starts_with("error: claim: "), "withdrawn");
}

/// The claims of *Album* and of *Trash*, two concepts of a program for photos.
const ALBUM: &str = "sig Picture {}\nsig Album {}\nsig State { holds: Album -> Picture }\n";
const TRASH: &str = "sig Item {}\nsig State { waiting: set Item }\n\
                     pred delete[pre, post: State, i: Item] {\n  i not in pre.waiting\n  post.waiting = pre.waiting + i\n}\n\
                     pred restore[pre, post: State, i: Item] {\n  i in pre.waiting\n  post.waiting = pre.waiting - i\n}\n";

/// What the two keep together, in a program where a deleted picture stays in its albums and is only hidden.
const TIES: &str = "open Album as A\nopen Trash as T\n\
                    one sig Same { picture: T/Item one -> one A/Picture }\n\
                    pred leaves[pre, post: A/State, i: T/Item] { post.holds = pre.holds }\n\
                    pred returns[pre, post: A/State, i: T/Item] { post.holds = pre.holds }\n\
                    -- \"What is restored is as it was.\"\n\
                    assert AsItWas {\n  all a, b, c: A/State, x, y, z: T/State, i: T/Item |\n    \
                    T/delete[x, y, i] and leaves[a, b, i] and T/restore[y, z, i] and returns[b, c, i] implies \
                    c.holds = a.holds\n}\ncheck AsItWas for 3\n";

/// The program of *Album* and *Trash*, with this file across the two.
fn photos(ties: &str) -> Project {
    common::alloy();
    let project = Project::new();
    project.configure("");
    let trash = common::entry("Trash").replace("A catalogue.", "A catalogue. What is restored is as it was.");
    project.concept("album", &common::entry("Album"), Some(ALBUM));
    project.concept("trash", &trash, Some(TRASH));
    project.write("src/syncs/TIES.als", ties);
    project
}

/// *Album* and *Trash* where a deleted picture leaves its albums, and goes back to none.
fn photos_that_lose_an_album() -> Project {
    let kept = "leaves[pre, post: A/State, i: T/Item] { post.holds = pre.holds }";
    assert!(TIES.contains(kept));
    photos(&TIES.replace(kept, &kept.replace(" }", " - A/Album -> Same.picture[i] }")))
}

#[test]
fn claims_across_concepts_open_those_of_each() {
    let project = photos(TIES);
    assert_eq!(told(&project, 0), Vec::<String>::new());
    let checks = |project: &Project| {
        let line = summary(&project.run(&["check"], ""));
        let counted: Vec<usize> = line.split(' ').filter_map(|word| word.parse().ok()).collect();
        assert_eq!(counted[0], counted[1], "{line}");
        counted[0]
    };
    let with = checks(&project);
    std::fs::remove_file(project.root().join("src/syncs/TIES.als")).unwrap();
    // Those of the file itself, and none of what it opens: consistent, all its declarations at once, its two
    // predicates, its pairs, its field, its claim.
    assert_eq!(with - checks(&project), 7);
    // A folder below another, with a hyphen, and one that begins with an accent.
    for (folder, name) in [("kept/trash-can", "Kept/Trash_can"), ("à-jeter", "À_jeter")] {
        let project = photos(&TIES.replace("open Trash", &format!("open {name}")));
        std::fs::create_dir_all(project.root().join("src/kept")).unwrap();
        std::fs::rename(project.root().join("src/trash"), project.root().join("src").join(folder)).unwrap();
        assert_eq!(told(&project, 0), Vec::<String>::new(), "{folder}");
    }
}

/// The folders are those of the settings, and a concept is named by its folder below that of the concepts.
#[test]
fn claims_across_concepts_lie_where_the_settings_say() {
    let project = photos_that_lose_an_album();
    let settings = "concepts = \"lib/photos\"\nsyncs = \"lib/joins\"\nshared = \"lib/shared\"\n";
    project.write("four-loops.toml", settings);
    std::fs::create_dir(project.root().join("lib")).unwrap();
    std::fs::rename(project.root().join("src"), project.root().join("lib/photos")).unwrap();
    std::fs::rename(project.root().join("lib/photos/syncs"), project.root().join("lib/joins")).unwrap();
    let broken = "error: claim: lib/joins/TIES.als:7: AsItWas breaks: \"What is restored is as it was.\"";
    assert_eq!(told(&project, 1)[0], broken);
}

/// A project that has words alone names no folder for them, and a file of that name is read nowhere.
#[test]
fn a_project_without_walls_has_no_claims_across_concepts() {
    let project = photos_that_lose_an_album();
    told(&project, 1);
    project.write("four-loops.toml", "concepts = \"src\"\n");
    for file in ["TIES.als", "src/TIES.als"] {
        project.write(file, &project.read("src/syncs/TIES.als"));
    }
    project.ok(&["page"]);
    assert_eq!(told(&project, 0), Vec::<String>::new());
    assert!(summary(&project.run(&["check"], "")).contains(" checks passed"), "those of each concept are tried");
}

/// `open run as R` is no Alloy, since `run` is a word that it keeps for itself.
#[test]
fn a_concept_whose_folder_is_a_word_of_alloy_is_opened() {
    let project = photos(&format!("open Order as R\n{TIES}sig Import {{ by: one R/Order, brought: set A/Picture }}\n"));
    project.concept("order", &common::entry("Order"), Some("sig Order {}\n"));
    assert_eq!(told(&project, 0), Vec::<String>::new());
}

#[test]
fn claims_across_concepts_open_a_proposal_before_what_it_replaces() {
    let project = photos(&TIES.replace("T/delete", "T/throw_away"));
    project.write("src/trash/CONCEPT.proposed.als", &TRASH.replace("delete", "throw_away"));
    assert_eq!(told(&project, 0), Vec::<String>::new());
    project.write("src/syncs/TIES.als", TIES);
    let gone = "error: claim: src/syncs/TIES.als:9:5: The name \"T/delete\" cannot be found.";
    assert_eq!(told(&project, 1), [gone]);
}

#[test]
fn an_edit_of_one_concept_tries_the_claims_across_again() {
    let more = "assert Waits { all x, y: T/State, i: T/Item | T/delete[x, y, i] implies x.waiting != y.waiting }\n";
    let project = photos(&format!("{TIES}{more}check Waits for 3\n"));
    let unquoted = |line: &String| line.contains("Waits quotes no sentence");
    assert!(told(&project, 0).iter().all(unquoted));
    assert!(earlier(&project.run(&["check"], "")));
    // Nothing in the claims of *Trash* themselves breaks for want of this line.
    project.write("src/trash/CONCEPT.als", &TRASH.replace("  i not in pre.waiting\n", ""));
    let broken: Vec<String> = told(&project, 1).into_iter().filter(|line| line.starts_with("error: ")).collect();
    assert_eq!(broken, ["error: claim: src/syncs/TIES.als:12: Waits breaks"]);
}

#[test]
fn a_word_renamed_in_a_concept_fails_the_claims_across() {
    let project = photos(TIES);
    assert_eq!(told(&project, 0), Vec::<String>::new());
    project.write("src/trash/CONCEPT.als", &TRASH.replace("restore", "bring_back"));
    let gone = "error: claim: src/syncs/TIES.als:9:47: The name \"T/restore\" cannot be found.";
    assert_eq!(told(&project, 1), [gone]);
}

/// The sentence stands in the entry of *Trash*, and not in that of *Album*; nothing says in which it is looked for.
#[test]
fn a_claim_across_concepts_quotes_a_sentence_of_some_entry() {
    let project = photos(&TIES.replace("as it was.\"", "as it once was.\""));
    let place = "claim: src/syncs/TIES.als:7: AsItWas states \"What is restored is as it";
    let drifted = "which no entry holds: the claims and the entries have drifted apart";
    assert_eq!(told(&project, 1), [format!("error: {place} once was.\", {drifted}")]);
    let project = photos(TIES);
    let entry = project.read("src/trash/CONCEPT.md").replace("is as it was.", "goes to its first album.");
    project.write("src/trash/CONCEPT.proposed.md", &entry);
    let changes = "which src/trash/CONCEPT.proposed.md changes: state the new sentence in TIES.als";
    assert_eq!(told(&project, 0), [format!("note: {place} was.\", {changes}")]);
}

/// Each thing bears the name by which the file opens its concept. The code may be wrong where each concept is right, so
/// that it is no question to the owner.
#[test]
fn a_break_across_concepts_shows_the_things_of_each() {
    let project = photos_that_lose_an_album();
    let lines = told(&project, 1);
    let broken = "error: claim: src/syncs/TIES.als:7: AsItWas breaks: \"What is restored is as it was.\"";
    assert_eq!(lines[0], broken);
    assert!(lines[1].starts_with("  a = A/State$") && lines[1].contains(", i = T/Item$"), "{lines:#?}");
    for (thing, holds) in [("A/State$", ": holds A/Album$"), ("T/State$", ": waiting T/Item$")] {
        let told = |line: &String| line.strip_prefix("  ").is_some_and(|line| line.starts_with(thing));
        assert!(lines.iter().any(|line| told(line) && line.contains(holds)), "{thing}: {lines:#?}");
    }
    let last = "  look first at the code that joins these concepts, then at what this file says of that code; where the \
                doubt is what one of them means, ask the owner about that one";
    assert_eq!(lines.last().unwrap(), last);
    let asked = project.run(&["question", "ask", "why", "--claim", "syncs.AsItWas"], "");
    assert_eq!(asked.code(), 2, "{}", asked.stderr());
}

#[test]
fn a_run_across_concepts_that_finds_nothing_blames_no_code() {
    let two = "run Two { some disj p, q: A/Picture | p != q } for 1\ncheck Same { no none } expect 1\n";
    let project = photos(&format!("{TIES}{two}"));
    let lines: Vec<String> = told(&project, 1).into_iter().filter(|line| !line.starts_with("note: ")).collect();
    assert_eq!(
        lines,
        [
            "error: claim: src/syncs/TIES.als:12: Two breaks",
            "  nothing satisfies it at its scope, `for 1`",
            "  raise the scope, to at least one atom for each thing that it names; where it leaves out what the code \
             does, to see a promise break, no promise here needs that, or something else in this file says it too",
            "error: claim: src/syncs/TIES.als:13: Same breaks",
            "  the assertion holds at its scope, `for 3`, where a counterexample was expected",
            "  remove `expect 1`, or mend the assertion",
        ]
    );
}

#[test]
fn what_the_claims_across_cannot_open_is_named() {
    // By its folder as it is written; a concept without claims.
    for opened in ["trash", "Loan"] {
        let project = photos(&TIES.replace("open Trash", &format!("open {opened}")));
        project.concept("loan", &common::entry("Loan"), None);
        let why = "claims open no module but `Album`, `Trash` and those of Alloy's own library";
        let refused = format!("error: claim: src/syncs/TIES.als:2:1: {why}, and `{opened}` is not one of them");
        assert_eq!(told(&project, 1), [refused]);
    }
    let project = photos(TIES);
    project.write("src/trash/CONCEPT.als", &format!("open loan\n{TRASH}"));
    let said = told(&project, 1);
    let own = "error: claim: src/trash/CONCEPT.als:1:1: claims open no module but those of Alloy's own library, and `loan` \
               is not one of them";
    let across = "error: claim: src/syncs/TIES.als: a text that it opens itself opens a file that is not there, as the \
                  check of that text says";
    assert_eq!(said, [own, across]);
}

/// The fact that conflicts may be that of a concept, which its own check cannot find: the finding does not deny it.
#[test]
fn claims_across_concepts_at_odds_with_a_fact_of_one_say_so() {
    let project = photos("open Album as A\none sig Cover { of: one A/Picture }\n");
    project.write("src/album/CONCEPT.als", &format!("{ALBUM}fact {{ no Picture }}\n"));
    let none = "consistent: the claims: no instance satisfies every fact of this file and of those that it opens up to scope \
                5; the declarations allow none, or a fact of what it opens";
    let said = told(&project, 1);
    assert_eq!(said.last().unwrap(), &format!("error: claim: src/syncs/TIES.als: {none}"));
}

/// The last line counts it as one concept more.
#[test]
fn claims_across_concepts_without_a_verdict_are_undecided() {
    let project = photos(HEAVY);
    project.configure(HURRIED);
    let run = project.run(&["check"], "");
    let last = run.lines(3).pop().unwrap();
    assert!(last.starts_with("undecided: the claims of 1 concept have no verdict"), "{last}");
    assert!(
        run.stdout().contains("note: claim: src/syncs/TIES.als:2: asserted: Heavy: undecided: "),
        "{}",
        run.stdout()
    );
}
