//! Claims: the sentences of an entry that a solver tries to break, stated in Alloy beside the
//! entry. All that runs Alloy is here. The report of a file of claims is cached under a digest of
//! all that decides it, so that an unchanged file starts no JVM.

mod alloy;
mod checks;
mod description;
mod settings;

use std::fs;
use std::path::Path;

use crate::shared::digest::digest;
use crate::shared::file::put;
pub use alloy::Setup;
pub use checks::{Kind, Report, Verdict};
pub use settings::{AlloySettings, SpecSettings};

/// The code of the checks and of what they read of a file of claims, whose digests key the cache:
/// a change to any runs Alloy again.
const CODE: [&str; 3] = [include_str!("checks.rs"), include_str!("description.rs"), include_str!("mod.rs")];

/// Checks a file of claims, and says whether the report came from the cache. A report with a
/// command left undecided is never cached, nor one of a file that changed meanwhile.
pub fn check(setup: &Setup, settings: &SpecSettings, file: &Path, fresh: bool) -> Result<(Report, bool), String> {
    let read = || fs::read(file).map_err(|error| format!("{}: {error}", file.display()));
    let text = read()?;
    let code = CODE.map(|source| digest(source.as_bytes())).join("\n");
    // A report names places by the file's path, so that two copies of one text have one each.
    let decided = format!("{}\n{}\n{}\n{code}\n{settings:?}", file.display(), digest(&text), setup.fingerprint());
    let cached = setup.cache.join(format!("report-{}.json", &digest(decided.as_bytes())[7..23]));
    let report = fs::read_to_string(&cached).ok().and_then(|text| serde_json::from_str(&text).ok());
    if let Some(report) = report.filter(|_| !fresh) {
        return Ok((report, true));
    }
    let mut runner = alloy::Runner::start(setup)?;
    let described = serde_json::from_value(runner.load("main", file)?);
    let description = described.map_err(|error| format!("the runner's description: {error}"))?;
    let scratch = tempfile::tempdir_in(&setup.cache).map_err(|error| error.to_string())?;
    let context = checks::Context { setup, root: file, scratch: scratch.path(), description: &description, settings };
    let report = checks::Checks::new(runner, context).run()?;
    if report.undecided == 0 && read()? == text {
        let text = serde_json::to_string(&report).expect("a report serializes");
        put(&cached, text.as_bytes()).map_err(|error| format!("{}: {error}", cached.display()))?;
    }
    Ok((report, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The report of a text of claims under these settings, checked in a cache of its own.
    fn report(text: &str, settings: &SpecSettings, alloy: &AlloySettings) -> Report {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("CONCEPT.als");
        fs::write(&file, text).unwrap();
        let setup = Setup::from_environment(alloy, &folder.path().join("cache")).expect("run in `nix develop`");
        let (first, cached) = check(&setup, settings, &file, false).unwrap();
        assert!(!cached, "the cache was empty");
        assert_eq!(check(&setup, settings, &file, false).unwrap(), (first.clone(), true), "nothing changed");
        first
    }

    /// The checks that failed, each with its subject.
    fn failed(report: &Report) -> Vec<(Kind, &str)> {
        let failed = report.verdicts.iter().filter(|verdict| !verdict.passed);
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
        let alloy = AlloySettings { timeout: 120, ..AlloySettings::default() };
        let report = report(text, &SpecSettings::default(), &alloy);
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
        let with = report(text, &SpecSettings::default(), &AlloySettings::default());
        let alone = SpecSettings { shortcuts: false, ..SpecSettings::default() };
        let without = report(text, &alone, &AlloySettings::default());
        assert!(failed(&with).contains(&(Kind::Distinct, "all1 and all2")), "{with:#?}");
        assert_eq!(failed(&with), failed(&without));
    }

    /// Each field contains the next: telling them all apart takes several instances, which the
    /// joint search must keep finding rather than stop after its first.
    #[test]
    fn shortcuts_keep_separating_until_no_instance_can() {
        let text = "sig B {}\nsig A { a, b, c, d, e, f: set B }\n\
                    fact { all x: A | x.a in x.b and x.b in x.c and x.c in x.d and x.d in x.e and x.e in x.f }\n";
        let with = report(text, &SpecSettings::default(), &AlloySettings::default());
        let alone = SpecSettings { shortcuts: false, ..SpecSettings::default() };
        let without = report(text, &alone, &AlloySettings::default());
        assert_eq!((failed(&with), failed(&without)), (vec![], vec![]));
        let runs = |report: &Report| report.runs.values().sum::<u32>();
        assert!(runs(&with) < runs(&without), "shortcuts save runs");
    }

    #[test]
    fn symbolic_bounds_give_the_same_verdicts_with_more_clauses() {
        let text = "sig B {}\nsig A { f, g: set B, next: lone A }\nsig C in A {}\n\
                    fact { all a: A | a.g in a.f and a not in a.^next }\nfun firsts: set A { A - A.next }\n\
                    assert Acyclic { no a: A | a in a.^next }\ncheck Acyclic for 3\n";
        let off = report(text, &SpecSettings::default(), &AlloySettings::default());
        let bounds = AlloySettings { symbolic_bounds: true, ..AlloySettings::default() };
        let on = report(text, &SpecSettings::default(), &bounds);
        assert_eq!(failed(&off), failed(&on));
        assert!(0 < off.clauses && off.clauses < on.clauses, "{} clauses, then {}", off.clauses, on.clauses);
    }
}
