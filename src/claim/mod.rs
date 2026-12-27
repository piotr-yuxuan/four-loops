// SPDX-License-Identifier: EUPL-1.2
//! Claims: the sentences of an entry that a solver tries to break, stated in Alloy beside the
//! entry. All that runs Alloy is here. The report of a file of claims is cached under a digest of
//! all that decides it, so that an unchanged file starts no JVM.

mod alloy;
mod checks;
mod counterexample;
mod description;
mod keyword;
mod sentence;
mod settings;

use std::collections::BTreeMap;
use std::fs;

use crate::shared::digest::digest;
use crate::shared::file::put;
pub use alloy::Failure;
use alloy::{Runner, Setup};
#[cfg(test)]
pub use checks::Kind;
pub use checks::{Claim, Outcome, Report, Verdict};
pub use description::Warning;
pub use settings::Settings;

/// The name of the file of a concept's claims, in its folder.
pub const FILE: &str = "CONCEPT.als";

/// The name of the file of the claims that several concepts keep together, in the folder of the synchronizations.
pub const TIES: &str = "TIES.als";

/// The code of the checks and of what they read of a file of claims, which keys the cache:
/// a change to any runs Alloy again.
const CODE: [&str; 5] = [
    include_str!("checks.rs"),
    include_str!("counterexample.rs"),
    include_str!("description.rs"),
    include_str!("mod.rs"),
    include_str!("sentence.rs"),
];

/// The claims of one item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// The path of the claims from the project's root, which every message about them names.
    pub path: String,
    pub text: String,
    /// The texts that the claims may open, by the name that they open each by.
    pub opens: BTreeMap<String, String>,
}

impl Item {
    /// Why Alloy would not read the claims as a person does, if so. Alloy ends a line at each
    /// of these characters, where a person sees one line go on, and so gives other places than theirs; what follows a
    /// carriage return in a comment is no comment.
    fn misread(&self) -> Option<Failure> {
        let text = self.text.replace("\r\n", "\n");
        let (at, separator) =
            text.char_indices().find(|(_, c)| ['\r', '\u{85}', '\u{2028}', '\u{2029}'].contains(c))?;
        let before = &text[..at];
        let line = before.matches('\n').count() + 1;
        let column = before.chars().rev().take_while(|&c| c != '\n').count() + 1;
        let named = match separator {
            '\r' => "a carriage return alone".into(),
            other => format!("the character U+{:04X}", u32::from(other)),
        };
        let reason = "where Alloy ends the line: write a newline, or remove it";
        Some(self.refused(Some((line, column)), &format!("{named}, {reason}")))
    }

    /// A refusal of these claims, by their path and by the line and the column in them, where there is one.
    fn refused(&self, at: Option<(usize, usize)>, reason: &str) -> Failure {
        let place = at.map(|(line, column)| format!(":{line}:{column}")).unwrap_or_default();
        Failure::Refused(None, format!("{}{place}: {}", self.path, reason.replace(alloy::PLACE, &self.path)))
    }
}

/// The ranks, from 0, of the lines of a file of claims that head those below them: the ones that are not indented.
pub fn heads(text: &str) -> Vec<usize> {
    let headed = |(_, line): &(usize, &str)| line.starts_with(|c: char| !c.is_whitespace());
    text.lines().enumerate().filter(headed).map(|(rank, _)| rank).collect()
}

/// Whether a line of a file of claims may decide to what the lines below it belong: it holds a brace, which opens or
/// closes a claim, or a mark that opens or closes a comment.
pub fn divides(line: &str) -> bool {
    ["{", "}", "/*", "*/"].iter().any(|mark| line.contains(mark))
}

/// Checks the claims of each item, in order, in one JVM, which starts only for those that the cache
/// does not know, or for all when `fresh` asks for Alloy again. What stops one item costs no other its
/// verdicts. Claims that Alloy would misread are refused without it, and so also where it is missing.
pub fn check(items: &[Item], settings: &Settings, fresh: bool) -> Vec<Result<Report, Failure>> {
    let mut checker = Setup::from_environment(settings).map(|setup| Checker { setup, runner: None });
    let reports = items.iter().map(|item| match (item.misread(), &mut checker) {
        (Some(refused), _) => Err(refused),
        (None, Ok(checker)) => checker.report(item, fresh),
        (None, Err(reason)) => Err(Failure::Missing(reason.clone())),
    });
    reports.collect()
}

/// The JVM of a check, from the first item that needs it to the end; it ends with this.
struct Checker {
    setup: Setup,
    /// None until an item needs it, and after one that ended it.
    runner: Option<Runner>,
}

impl Checker {
    /// The report on an item, from the cache unless it is `fresh`. A report that lacks a verdict is never
    /// cached, nor one whose search for the facts that conflict was cut short, nor one of a solver that nobody asked
    /// for: the right one may load tomorrow.
    fn report(&mut self, item: &Item, fresh: bool) -> Result<Report, Failure> {
        let setup = &self.setup;
        // A text of which the claims never write each part of the name is none that they open: `open Kept / Shelf` opens
        // `Kept/Shelf` too.
        let named = |name: &str| name.split('/').all(|part| item.text.contains(part));
        let opened: Vec<_> = item.opens.iter().filter(|(name, _)| named(name)).collect();
        let decided =
            digest(format!("{}\n{}\n{}\n{opened:?}", setup.fingerprint(), CODE.concat(), item.text).as_bytes());
        let kept = setup.cache.join(format!("report-{}.json", &decided[7..23]));
        let report = fs::read_to_string(&kept).ok().and_then(|text| serde_json::from_str::<Report>(&text).ok());
        if let Some(report) = report.filter(|_| !fresh) {
            return Ok(Report { cached: true, ..report.at(&item.path) });
        }
        let mut runner = self.runner.take().map_or_else(|| Runner::start(setup), Ok)?;
        let report = runner.load(item).and_then(|description| {
            let context = checks::Context { setup, item, description: &description };
            checks::Checks::new(&mut runner, context).run()
        });
        // Alloy may refuse a text and go on; any other failure ends the JVM.
        if matches!(report, Ok(_) | Err(Failure::Refused(..))) {
            self.runner = Some(runner);
        }
        let report = report.map_err(|failure| match failure {
            Failure::Refused(Some(at), reason) => item.refused(Some(at), &keyword::explained(&item.text, at, reason)),
            Failure::Refused(None, reason) => item.refused(None, &reason),
            other => other,
        })?;
        if !report.undecided() && !report.cut_short && report.warning.is_none() {
            let text = serde_json::to_string(&report).expect("a report serializes");
            put(&kept, text.as_bytes()).map_err(|error| format!("{}: {error}", kept.display()))?;
        }
        Ok(report.at(&item.path))
    }
}

#[cfg(test)]
mod tests {
    use super::checks::Kind;
    use super::*;

    /// The report of a text of claims under these settings, checked in a cache of its own.
    fn report(text: &str, settings: &Settings) -> Report {
        let folder = tempfile::tempdir().unwrap();
        let mut setup = Setup::from_environment(settings).expect("run in `nix develop`");
        setup.cache = folder.path().join("cache");
        let item = Item { path: "src/shelf/CONCEPT.als".into(), text: text.into(), opens: BTreeMap::new() };
        let mut checker = Checker { setup, runner: None };
        let first = checker.report(&item, false).unwrap();
        assert!(!first.cached, "the cache was empty");
        let kept = Report { cached: true, ..first.clone() };
        assert_eq!(checker.report(&item, false).unwrap(), kept, "nothing changed");
        first
    }

    /// Alloy itself is asked for each word of the list, and for some that look like one of its own.
    #[test]
    fn alloy_keeps_each_of_its_words_for_itself() {
        let setup = Setup::from_environment(&Settings::default()).expect("run in `nix develop`");
        let folder = tempfile::tempdir().unwrap();
        let mut checker = Checker { setup: Setup { cache: folder.path().join("cache"), ..setup }, runner: None };
        let mut refused = |word: &str| {
            let text = format!("sig B {{}}\nsig A {{ {word}: set B }}\n");
            let item = Item { path: "src/shelf/CONCEPT.als".into(), text, opens: BTreeMap::new() };
            checker.report(&item, false).err().map(|failure| failure.to_string())
        };
        for word in keyword::KEYWORDS.split_whitespace() {
            let said = refused(word).unwrap_or_else(|| panic!("{word} names a field"));
            assert!(said.contains(&format!("`{word}` is a word that Alloy keeps for itself: ")), "{said}");
        }
        for word in ["time", "step", "trace", "event", "next", "prev"] {
            assert_eq!(refused(word), None, "{word}");
        }
    }

    /// The line `claims:` of `check --fresh` says `with optimised natives`, without which no measure of Alloy counts.
    #[test]
    fn the_native_solver_is_optimised_once_it_is_there() {
        let folder = tempfile::tempdir().unwrap();
        let setup = Setup::from_environment(&Settings::default()).expect("run in `nix develop`");
        let setup = Setup { native: Some(folder.path().to_owned()), ..setup };
        assert_eq!(setup.optimised(), None);
        let library = folder.path().join("libminisat.so");
        fs::write(&library, "").unwrap();
        assert_eq!(setup.optimised(), Some(library));
    }

    /// The claims of a shelf, which another file opens: an assertion that nothing checks is theirs to mend.
    const SHELF: &str = "sig Book {}\nsig Shelf { on: set Book }\nassert Unasked { no none }\n";

    /// Claims in the folder of the synchronizations, which may open these texts, and what the check of them gives.
    fn opening(checker: &mut Checker, text: &str, opens: &[(&str, &str)]) -> Result<Report, Failure> {
        let opens = opens.iter().map(|&(name, text)| (name.into(), text.into())).collect();
        checker.report(&Item { path: "src/syncs/TIES.als".into(), text: text.into(), opens }, false)
    }

    /// No check is made of what is opened, and the case shows its things too. A line `module` changes nothing, though
    /// Alloy looks for what is opened from there.
    #[test]
    fn a_file_opens_the_texts_that_it_is_given() {
        let folder = tempfile::tempdir().unwrap();
        let setup = Setup::from_environment(&Settings::default()).expect("run in `nix develop`");
        let mut checker = Checker { setup: Setup { cache: folder.path().join("cache"), ..setup }, runner: None };
        for (first, name) in [("", "Shelf"), ("module src/syncs/TIES\n", "Kept/Old_shelf"), ("", "Étagère")] {
            let text = format!(
                "{first}open {name} as S\nsig Loan {{ of: one S/Book }}\n\
                 assert Gone {{ all l: Loan | no on.(l.of) }}\ncheck Gone for 2\n"
            );
            let report = opening(&mut checker, &text, &[(name, SHELF)]).unwrap();
            assert_eq!(failed(&report), [(Kind::Asserted, "Gone")], "{name}");
            let case = report.verdicts.iter().find_map(|v| v.claim.as_ref()?.counterexample.clone()).unwrap();
            assert!(case.iter().any(|line| line.starts_with("Loan$") && line.contains(": of S/Book$")), "{case:#?}");
            assert!(case.iter().any(|line| line.starts_with("S/Shelf$") && line.contains(": on S/Book$")), "{case:#?}");
        }
        let refused = |opened: &str, checker: &mut Checker| {
            opening(checker, "open Shelf as S\nsig Loan { of: one S/Book }\n", &[("Shelf", opened)])
                .unwrap_err()
                .to_string()
        };
        let unread = refused("sig Book {}\nsig Shelf { on: set Novel }\n", &mut checker);
        assert!(unread.starts_with("src/syncs/TIES.als: in `Shelf`, which it opens: "), "{unread}");
        assert!(unread.contains("\"Novel\" cannot be found"), "{unread}");
        let renamed = refused("sig Novel {}\nsig Shelf { on: set Novel }\n", &mut checker);
        assert!(renamed.starts_with("src/syncs/TIES.als:2:"), "{renamed}");
    }

    #[test]
    fn the_verdicts_change_with_an_opened_text() {
        let folder = tempfile::tempdir().unwrap();
        let setup = Setup::from_environment(&Settings::default()).expect("run in `nix develop`");
        let mut checker = Checker { setup: Setup { cache: folder.path().join("cache"), ..setup }, runner: None };
        let few = SHELF.replace("set Book", "lone Book");
        // Alloy opens the second by the same name as if it were written without the spaces.
        for (name, written) in [("Shelf", "Shelf"), ("Kept/Shelf", "Kept / Shelf")] {
            let ties = format!("open {written} as S\nassert Few {{ all s: S/Shelf | lone s.on }}\ncheck Few for 2\n");
            let mut checked = |shelf: &str, loan: &str| {
                let report = opening(&mut checker, &ties, &[(name, shelf), ("Kept/Loan", loan)]).unwrap();
                (report.cached, failed(&report).len())
            };
            assert_eq!(checked(SHELF, "sig Loan {}\n"), (false, 1), "{written}");
            assert_eq!(checked(&few, "sig Loan {}\n"), (false, 0), "{written}: the shelf changed");
            let reader = "sig Loan {}\nsig Reader {}\n";
            assert_eq!(checked(&few, reader), (true, 0), "{written}: the file never names the loan");
            assert_eq!(checked(SHELF, "sig Loan {}\n"), (true, 1), "{written}");
        }
    }

    /// The checks that failed, each with its subject.
    fn failed(report: &Report) -> Vec<(Kind, &str)> {
        let failed = report.verdicts.iter().filter(|verdict| verdict.outcome != Outcome::Passed);
        failed.map(|verdict| (verdict.kind, verdict.subject.as_str())).collect()
    }

    /// The verdicts of four-loops 0.1.0 on the concepts of a real project, kept from its record
    /// (`docs/research/the-tool-at-0.1/examples/static-sql-lineage/README.md`, *Verdicts*): 41
    /// checks; one run for consistency and one for non-vacuity; 8 pairs of one type, told apart in
    /// fewer runs than pairs, but in some; one run for each of the 28 fields and subset signatures;
    /// the file's 10 commands.
    #[test]
    fn the_example_of_static_sql_lineage_keeps_its_verdicts() {
        let text = include_str!("../../tests/fixtures/static-sql-lineage.als");
        let report = report(text, &Settings { timeout: 120, ..Settings::default() });
        assert_eq!((failed(&report), report.verdicts.len(), report.undecided()), (vec![], 41, false));
        let runs = |kind: Kind| report.runs.get(kind.word()).copied().unwrap_or(0);
        assert_eq!([Kind::Consistent, Kind::NotVacuous, Kind::Independent, Kind::Asserted].map(runs), [1, 1, 28, 10]);
        assert!((1..8).contains(&runs(Kind::Distinct)), "{:?}", report.runs);
    }

    /// The claims that `docs/reference/claims.md` gives as its example, some text of theirs replaced.
    fn example(from: &str, to: &str) -> String {
        let page = include_str!("../../docs/reference/claims.md");
        let (_, claims) = page.split_once("```alloy\n").unwrap();
        let (claims, _) = claims.split_once("```").unwrap();
        assert!(claims.contains(from), "the example holds {from:?}");
        claims.replacen(from, to, 1)
    }

    #[test]
    fn each_claim_has_its_sentence_and_its_line() {
        let text = example("", "");
        let report = report(&text, &Settings::default());
        assert_eq!(failed(&report), vec![]);
        let line = |start: &str| 1 + text.lines().position(|line| line.starts_with(start)).unwrap();
        let claims = report.verdicts.iter().filter_map(|verdict| Some((verdict, verdict.claim.as_ref()?)));
        let claims: Vec<_> = claims.map(|(v, claim)| (v.subject.as_str(), v.line, claim.sentence.as_deref())).collect();
        let story =
            "After a piece of work is started as a run, and the run ends, whoever asks later is told how it ended";
        let expected = [
            ("EndsOnce", Some(line("assert EndsOnce")), Some("A run ends once.")),
            ("Story", Some(line("run Story")), Some(story)),
        ];
        assert_eq!(claims, expected);
    }

    /// `f` and `g` can each be non-empty; both at once ask for twelve pigeons in eleven holes, which no search settles
    /// in time. Only the shortcut that asks for both is then without an answer.
    #[test]
    fn a_shortcut_past_its_deadline_leaves_no_verdict_missing() {
        let ones = |name: &str, count: usize| (0..count).map(|n| format!("{name}{n}")).collect::<Vec<_>>().join(", ");
        let text = format!(
            "abstract sig Pigeon {{}}\none sig {} extends Pigeon {{}}\nabstract sig Hole {{}}\n\
             one sig {} extends Hole {{}}\none sig Loft {{ nests: Pigeon -> lone Hole }}\n\
             sig A {{ f, g: set Pigeon }}\n\
             fact {{ (some f and some g) implies (all p: Pigeon | one Loft.nests[p]) and \
             (all h: Hole | lone Loft.nests.h) }}\n",
            ones("P", 12),
            ones("H", 11)
        );
        let report = report(&text, &Settings { timeout: 3, ..Settings::default() });
        assert_eq!((failed(&report), report.undecided()), (vec![], false));
        assert!(report.runs[Kind::NotVacuous.word()] > 1, "both at once were settled in time: {:?}", report.runs);
    }

    #[test]
    fn each_check_names_its_own_assertion() {
        let assertion = |name: &str| format!("-- \"{name} holds.\"\nassert {name} {{ no none }}\ncheck {name}\n");
        let report = report(&["One", "Two"].map(assertion).concat(), &Settings::default());
        let claims = report.verdicts.iter().filter_map(|v| Some((v.line?, v.claim.as_ref()?.sentence.as_deref()?)));
        assert_eq!(claims.collect::<Vec<_>>(), [(2, "One holds."), (5, "Two holds.")]);
    }

    /// The solver chooses the atoms, so that the test follows the names that it gave.
    #[test]
    fn a_broken_claim_shows_its_case_by_name() {
        for (from, to) in [("", ""), ("check EndsOnce", "Again: check EndsOnce")] {
            let text = example(" and no pre.outcome[r]", "").replacen(from, to, 1);
            let report = report(&text, &Settings::default());
            let broken: Vec<&Verdict> = report.verdicts.iter().filter(|v| v.outcome == Outcome::Failed).collect();
            let [broken] = broken.as_slice() else { panic!("one claim breaks: {report:#?}") };
            let claim = broken.claim.as_ref().expect("a command of the file");
            let lines = claim.counterexample.as_ref().expect("a claim that breaks has a case");
            let values: Vec<_> = lines[0].split(", ").map(|value| value.split_once(" = ").unwrap()).collect();
            let [("pre", pre), ("post", post), ("r", run)] = values[..] else { panic!("three variables: {lines:#?}") };
            let ending = |moment: &str| {
                let line = lines.iter().find(|line| line.starts_with(&format!("{moment}: started "))).unwrap();
                let (_, outcome) = line.split_once("; outcome ").unwrap();
                let of_run = |tuple: &str| tuple.strip_prefix(&format!("{run} -> ")).map(str::to_owned);
                outcome.split(", ").find_map(of_run).unwrap()
            };
            let endings = [ending(pre), ending(post)];
            assert_ne!(endings[0], endings[1], "the run ends twice: {lines:#?}");
            for ending in endings {
                assert!(["Done$0", "Failed$0", "Interrupted$0"].contains(&ending.as_str()), "{ending}");
            }
        }
    }

    /// A block without a name shows its own variables, and not those of the predicates that it calls.
    #[test]
    fn a_block_without_a_name_shows_its_variables() {
        let text = example(
            "check EndsOnce for 4",
            "check EndsOnce for 4\ncheck { all pre, post: State | not step[pre, post] } for 3",
        );
        let report = report(&text, &Settings::default());
        let case = report.verdicts.iter().find_map(|verdict| verdict.claim.as_ref()?.counterexample.as_ref()).unwrap();
        let names = case[0].split(", ").map(|value| value.split_once(" = ").unwrap().0);
        assert_eq!(names.collect::<Vec<_>>(), ["pre", "post"]);
    }

    /// `f` and `g` are one, and so are the two functions; nothing else is.
    #[test]
    fn each_pair_that_nothing_tells_apart_is_found_and_no_other() {
        let text = "sig B {}\nsig A { f, g, h: set B }\nfact Same { all a: A | a.g = a.f }\n\
                    fun all1: A -> B { f + h }\nfun all2: A -> B { h + g }\n";
        let report = report(text, &Settings::default());
        let same = failed(&report).into_iter().filter(|(kind, _)| *kind == Kind::Distinct);
        assert_eq!(same.map(|(_, pair)| pair).collect::<Vec<_>>(), ["A.f and A.g", "all1 and all2"]);
    }

    /// Each field contains the next: telling the fifteen pairs apart takes several instances, which the
    /// joint search must keep finding rather than stop after its first.
    #[test]
    fn pairs_are_told_apart_together_until_none_is_left() {
        let text = "sig B {}\nsig A { a, b, c, d, e, f: set B }\n\
                    fact { all x: A | x.a in x.b and x.b in x.c and x.c in x.d and x.d in x.e and x.e in x.f }\n";
        let report = report(text, &Settings::default());
        assert_eq!(failed(&report), vec![]);
        assert!(report.runs[Kind::Distinct.word()] < 15, "fewer runs than pairs: {:?}", report.runs);
    }

    /// The solver chooses the instance, so that a fact has the two fields differ in every one.
    #[test]
    fn a_pair_that_another_check_told_apart_takes_no_run() {
        let report = report("sig B {}\nsig A { f, g: set B }\nfact { some f - g }\n", &Settings::default());
        assert_eq!((failed(&report), report.runs.get(Kind::Distinct.word())), (vec![], None));
    }

    /// `C` is empty and `f` is `g` at every scope: one failure of each kind, tried again at a larger scope alone.
    #[test]
    fn a_check_that_fails_is_tried_again_at_a_larger_scope_alone() {
        let text = "sig B {}\nsig A { f, g: set B }\nsig C {}\nfact { no C and f = g }\n";
        let runs = |confirm_scope: u32| {
            let report = report(text, &Settings { confirm_scope, ..Settings::default() });
            assert!(failed(&report).contains(&(Kind::NotVacuous, "C")), "{report:#?}");
            [Kind::NotVacuous, Kind::Distinct].map(|kind| report.runs[kind.word()])
        };
        let once = runs(Settings::default().scope);
        assert_eq!(runs(Settings::default().confirm_scope), once.map(|runs| runs + 1));
        assert_eq!(once, [6, 1], "one for all, one for each subject, and one for the pair");
    }
}
