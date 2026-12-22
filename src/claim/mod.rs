//! Claims: the sentences of an entry that a solver tries to break, stated in Alloy beside the
//! entry. All that runs Alloy is here. The report of a file of claims is cached under a digest of
//! all that decides it, so that an unchanged file starts no JVM.

mod alloy;
mod checks;
mod description;
mod settings;

use std::fs;

use crate::shared::digest::digest;
use crate::shared::file::put;
pub use alloy::{Failure, Setup};
pub use checks::{Outcome, Report};
pub use settings::Settings;

/// The name of the file of a concept's claims, in its folder.
pub const FILE: &str = "CONCEPT.als";

/// The code of the checks and of what they read of a file of claims, whose digests key the cache:
/// a change to any runs Alloy again.
const CODE: [&str; 3] = [include_str!("checks.rs"), include_str!("description.rs"), include_str!("mod.rs")];

/// The claims of one item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// The path of the claims from the project's root, which every message about them names.
    pub path: String,
    pub text: String,
}

impl Item {
    /// Why Alloy would not read the claims as a person does, with the place, if so. Alloy ends a line at a carriage
    /// return alone, where a person sees one line go on: what follows one in a comment is no comment.
    pub fn misread(&self) -> Option<String> {
        let text = self.text.replace("\r\n", "\n");
        let (before, _) = text.split_once('\r')?;
        let line = before.matches('\n').count() + 1;
        let column = before.chars().rev().take_while(|&c| c != '\n').count() + 1;
        let reason = "a carriage return alone, where Alloy ends the line: write a newline, or remove it";
        Some(format!("{}:{line}:{column}: {reason}", self.path))
    }
}

/// Whether a line of a file of claims may decide to what the lines below it belong: it holds a brace, which opens or
/// closes a claim, or a mark that opens or closes a comment.
pub fn divides(line: &str) -> bool {
    ["{", "}", "/*", "*/"].iter().any(|mark| line.contains(mark))
}

/// Checks an item's claims, and says whether the report came from the cache, unless `fresh` asks for
/// Alloy again. A report with a command left undecided is never cached. Alloy reads the text alone, in a
/// folder that holds nothing else: claims open no file but those of Alloy's own library.
pub fn check(setup: &Setup, item: &Item, fresh: bool) -> Result<(Report, bool), Failure> {
    let code = CODE.map(|source| digest(source.as_bytes())).join("\n");
    let text = digest(item.text.as_bytes());
    let decided = format!("{}\n{text}\n{}\n{code}\n{:?}", item.path, setup.fingerprint(), setup.settings);
    let cached = setup.cache.join(format!("report-{}.json", &digest(decided.as_bytes())[7..23]));
    let report = fs::read_to_string(&cached).ok().and_then(|text| serde_json::from_str(&text).ok());
    if let Some(report) = report.filter(|_| !fresh) {
        return Ok((report, true));
    }
    let mut runner = alloy::Runner::start(setup)?;
    let scratch = tempfile::tempdir_in(&setup.cache).map_err(|error| error.to_string())?;
    let folder = scratch.path().canonicalize().map_err(|error| error.to_string())?;
    let file = folder.join(FILE);
    fs::write(&file, &item.text).map_err(|error| format!("{}: {error}", file.display()))?;
    let named = |failure| match failure {
        Failure::Refused(reason) => Failure::Refused(reason.replace(&*file.to_string_lossy(), &item.path)),
        other => other,
    };
    let described = runner.load("main", &file).map_err(named)?;
    let description =
        serde_json::from_value(described).map_err(|error| format!("the runner's description: {error}"))?;
    let context = checks::Context { setup, root: &file, path: &item.path, scratch: &folder, description: &description };
    let report = checks::Checks::new(runner, context).run().map_err(named)?;
    if report.undecided == 0 {
        let text = serde_json::to_string(&report).expect("a report serializes");
        put(&cached, text.as_bytes()).map_err(|error| format!("{}: {error}", cached.display()))?;
    }
    Ok((report, false))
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
        let item = Item { path: "src/shelf/CONCEPT.als".into(), text: text.into() };
        let (first, cached) = check(&setup, &item, false).unwrap();
        assert!(!cached, "the cache was empty");
        assert_eq!(check(&setup, &item, false).unwrap(), (first.clone(), true), "nothing changed");
        first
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
    fn the_claims_of_static_sql_lineage_keep_their_verdicts() {
        let text = include_str!("../../tests/fixtures/static-sql-lineage.als");
        let report = report(text, &Settings { timeout: 120, ..Settings::default() });
        assert_eq!((failed(&report), report.verdicts.len(), report.undecided), (vec![], 41, 0));
        let runs = |kind: Kind| report.runs.get(kind.word()).copied().unwrap_or(0);
        assert_eq!([Kind::Consistent, Kind::NotVacuous, Kind::Independent, Kind::Asserted].map(runs), [1, 1, 28, 10]);
        assert_eq!(report.pairs, 8);
        assert!((1..8).contains(&runs(Kind::Distinct)), "{:?}", report.runs);
    }

    #[test]
    fn shortcuts_change_the_runs_and_not_the_verdicts() {
        let text = "sig B {}\nsig A { f, g, h: set B }\nfact Same { all a: A | a.g = a.f }\n\
                    fun all1: A -> B { f + h }\nfun all2: A -> B { h + g }\n";
        let with = report(text, &Settings::default());
        let alone = Settings { shortcuts: false, ..Settings::default() };
        let without = report(text, &alone);
        assert!(failed(&with).contains(&(Kind::Distinct, "all1 and all2")), "{with:#?}");
        assert_eq!(failed(&with), failed(&without));
    }

    /// Each field contains the next: telling them all apart takes several instances, which the
    /// joint search must keep finding rather than stop after its first.
    #[test]
    fn shortcuts_keep_separating_until_no_instance_can() {
        let text = "sig B {}\nsig A { a, b, c, d, e, f: set B }\n\
                    fact { all x: A | x.a in x.b and x.b in x.c and x.c in x.d and x.d in x.e and x.e in x.f }\n";
        let with = report(text, &Settings::default());
        let alone = Settings { shortcuts: false, ..Settings::default() };
        let without = report(text, &alone);
        assert_eq!((failed(&with), failed(&without)), (vec![], vec![]));
        let runs = |report: &Report| report.runs.values().sum::<u32>();
        assert!(runs(&with) < runs(&without), "shortcuts save runs");
    }

    #[test]
    fn symbolic_bounds_give_the_same_verdicts_with_more_clauses() {
        let text = "sig B {}\nsig A { f, g: set B, next: lone A }\nsig C in A {}\n\
                    fact { all a: A | a.g in a.f and a not in a.^next }\nfun firsts: set A { A - A.next }\n\
                    assert Acyclic { no a: A | a in a.^next }\ncheck Acyclic for 3\n";
        let off = report(text, &Settings::default());
        let bounds = Settings { symbolic_bounds: true, ..Settings::default() };
        let on = report(text, &bounds);
        assert_eq!(failed(&off), failed(&on));
        assert!(0 < off.clauses && off.clauses < on.clauses, "{} clauses, then {}", off.clauses, on.clauses);
    }
}
