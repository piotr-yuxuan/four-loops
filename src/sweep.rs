//! The whole tree checked against the vocabulary, and `code.toml` against the code, for
//! commit and CI.
//!
//! The edit hook judges what one edit adds; the sweep judges every file, since residue can
//! sit in files that no edit touched. A violation fails the sweep, or advises, as the project's
//! settings say of its rule. A baseline lists the violations that a codebase had when it
//! adopted the tool, by rule and name: they are accepted and no longer told, and the entries
//! that no longer occur are reported, for `--prune` to remove, so that the baseline only shrinks.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::adapter::{self, Declaration, Kind};
use crate::rules::{Context, Rule, Rules, Violation};
use crate::store::{self, Code, Stores};

/// `baseline.toml`: the violations accepted when the tool was adopted.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Baseline {
    #[serde(default)]
    pub accepted: Vec<Accepted>,
}

/// A violation accepted wherever it occurs: by its rule and its name, not its place, so that
/// moving code keeps it accepted.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Accepted {
    pub rule: Rule,
    pub name: String,
}

impl Accepted {
    fn of(violation: &Violation) -> Accepted {
        Accepted { rule: violation.rule, name: violation.name.clone() }
    }
}

/// Every file under the project's root that the adapter or the word checks read, files that
/// git ignores and every store left out, by its path relative to the root, with its text.
pub fn files(context: &Context) -> impl Iterator<Item = (String, String)> + '_ {
    let root = &context.stores.root().root;
    let walk = ignore::WalkBuilder::new(root).hidden(false).filter_entry(|e| e.file_name() != ".git").build();
    walk.filter_map(Result::ok).filter(|item| item.file_type().is_some_and(|t| t.is_file())).filter_map(|item| {
        let path = context.project_path(item.path()).filter(|path| !path.split('/').any(|part| part == store::DIR))?;
        let read = context.adapted(&path) || context.worded(&path);
        read.then(|| fs::read_to_string(item.path()).ok().map(|text| (path, text))).flatten()
    })
}

/// The violations of the tree, in path and line order: the rules' in every file that `files`
/// gives, each judged by its own stores; then those of each store's `code.toml` against the
/// adapted files' declarations outside tests in the files that the store covers: a type's
/// name defined twice where `Stores::related` makes the two one, a home that names no type,
/// an operation that names no function.
pub fn violations(stores: &Stores) -> Result<Vec<Violation>, String> {
    let contexts = (stores.all())
        .map(|(folder, _)| Context::read(stores.clone(), folder).map(|context| (folder, context)))
        .collect::<Result<BTreeMap<&str, Context>, String>>()?;
    let mut violations = Vec::new();
    let mut declared: Vec<(String, Declaration)> = Vec::new();
    for (path, text) in files(&contexts[""]) {
        let context = &contexts[stores.nearest(&path)];
        if context.adapted(&path) {
            let declarations = adapter::declarations(&text);
            violations.extend(context.declarations(&path, &declarations));
            declared.extend(declarations.into_iter().filter(|d| !d.test).map(|d| (path.clone(), d)));
        } else {
            violations.extend(context.text(&path, &text));
        }
    }
    // Where each type is defined, in path and line order rather than the walk's, an associated
    // type of a trait's impl left out.
    declared.sort_by(|(a, x), (b, y)| (a, x.line).cmp(&(b, y.line)));
    let mut types: BTreeMap<&str, Vec<(&str, usize)>> = BTreeMap::new();
    for (path, declaration) in declared.iter().filter(|(_, d)| d.kind.is_type() && !d.fixed) {
        types.entry(declaration.name.as_str()).or_default().push((path.as_str(), declaration.line));
    }
    for (name, places) in &types {
        let homes = |path: &str| contexts[stores.nearest(path)].homing(name);
        let twin =
            |(a, x): &&(&str, usize)| places.iter().any(|(b, y)| (a, x) != (b, y) && stores.related(a, b, &homes(a)));
        let twins: Vec<&(&str, usize)> = places.iter().filter(twin).collect();
        let [_, (path, line), ..] = twins.as_slice() else { continue };
        let all: Vec<String> = twins.iter().map(|(path, line)| format!("{path}:{line}")).collect();
        let message = format!(
            "{path}:{line}: `{name}` is defined {} times outside tests, at {}: a home names a type by its name \
             alone, so each needs a name of its own.",
            twins.len(),
            all.join(", ")
        );
        let (path, line) = (*path, *line);
        violations.push(Violation { path: path.into(), line, rule: Rule::DefinedTwice, name: (*name).into(), message });
    }
    for (folder, _) in stores.all() {
        violations.extend(bindings(folder, &stores.code(folder)?, &declared));
    }
    violations.sort();
    Ok(violations)
}

/// The violations of a store's `code.toml` against the declarations of the files that it
/// covers: a home that names no type, an operation that names no function, by the name that
/// an operation gives it: `name` free, `Type::name` in an impl of `Type` or in the trait `Type`.
fn bindings(folder: &str, code: &Code, declared: &[(String, Declaration)]) -> Vec<Violation> {
    let covered: Vec<&Declaration> =
        (declared.iter()).filter(|(path, _)| store::covers(folder, path)).map(|(_, d)| d).collect();
    let types: BTreeSet<&str> =
        covered.iter().filter(|d| d.kind.is_type() && !d.fixed).map(|d| d.name.as_str()).collect();
    let functions: BTreeSet<String> = (covered.iter())
        .filter(|d| d.kind == Kind::Function)
        .map(|d| d.scope.as_ref().map_or_else(|| d.name.clone(), |scope| format!("{scope}::{}", d.name)))
        .collect();
    let path = Path::new(folder).join(store::DIR).join(store::CODE).to_string_lossy().replace('\\', "/");
    let violation = |rule, name: &str, message: String| Violation {
        path: path.clone(),
        line: 0,
        rule,
        name: name.into(),
        message: format!("{path}: {message}"),
    };
    let mut violations = Vec::new();
    for (concept, binding) in &code.concept {
        violations.extend(binding.home.iter().filter(|home| !types.contains(home.as_str())).map(|home| {
            let message = format!(
                "the home of {concept} names `{home}`, which no adapted file defines as a type outside tests: \
                 define the type, or take it out of the home."
            );
            violation(Rule::UnknownHome, home, message)
        }));
        violations.extend(binding.functions().filter(|symbol| !functions.contains(*symbol)).map(|symbol| {
            let message = format!(
                "the operations of {concept} name `{symbol}`, which is no function of the adapted files outside \
                 tests: write each `name: what it does`, with a free function's name, or `Type::name` for a \
                 function of an impl or a trait."
            );
            violation(Rule::UnknownOperation, symbol, message)
        }));
    }
    violations
}

/// What the sweep tells of a tree's violations, those that the baseline accepts left out.
pub struct Judged<'a> {
    /// Those of a rule that refuses, which fail the sweep.
    pub failing: Vec<&'a Violation>,
    pub advice: Vec<&'a Violation>,
    /// The baseline's entries that match no violation any more.
    pub stale: Vec<&'a Accepted>,
}

/// Judges a tree's violations by its baseline and by the rules that the project has refuse.
pub fn judge<'a>(violations: &'a [Violation], baseline: &'a Baseline, rules: &Rules) -> Judged<'a> {
    let accepted: BTreeSet<&Accepted> = baseline.accepted.iter().collect();
    let found: BTreeSet<Accepted> = violations.iter().map(Accepted::of).collect();
    let told = violations.iter().filter(|v| !accepted.contains(&Accepted::of(v)));
    let (failing, advice) = told.partition(|v| rules.refuses(v.rule));
    let stale = baseline.accepted.iter().filter(|entry| !found.contains(*entry)).collect();
    Judged { failing, advice, stale }
}

/// The baseline that accepts every current violation of a rule, whether it refuses or advises;
/// a word that may well mean something else where it stands breaks none.
pub fn baseline_of(violations: &[Violation]) -> Baseline {
    let accepted: BTreeSet<Accepted> =
        violations.iter().filter(|v| v.rule != Rule::Advised).map(Accepted::of).collect();
    Baseline { accepted: accepted.into_iter().collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn violation(path: &str, rule: Rule, name: &str) -> Violation {
        Violation { path: path.into(), line: 1, rule, name: name.into(), message: String::new() }
    }

    #[test]
    fn the_baseline_accepts_what_it_lists_and_reports_what_no_longer_occurs() {
        let violations = [
            violation("src/a.rs", Rule::Homeless, "Old"),
            violation("src/b.rs", Rule::Homeless, "Old"),
            violation("src/a.rs", Rule::Rejected, "NodeList"),
            violation("src/b.rs", Rule::Advised, "source_rows"),
        ];
        let baseline = Baseline {
            accepted: vec![
                Accepted { rule: Rule::Homeless, name: "Old".into() },
                Accepted { rule: Rule::Retired, name: "Holder".into() },
            ],
        };
        let names = |violations: &[&Violation]| violations.iter().map(|v| v.name.clone()).collect::<Vec<_>>();
        let raised = Rules { refuse: [Rule::Rejected].into() };
        let judged = judge(&violations, &baseline, &raised);
        assert_eq!(
            (names(&judged.failing), names(&judged.advice)),
            (vec!["NodeList".into()], vec!["source_rows".into()])
        );
        assert_eq!(judged.stale.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["Holder"]);
        let judged = judge(&violations, &baseline, &Rules::default());
        assert!(judged.failing.is_empty() && names(&judged.advice) == ["NodeList", "source_rows"]);
    }

    #[test]
    fn a_baseline_of_the_violations_accepts_them_all_but_advice() {
        let violations = [
            violation("src/a.rs", Rule::Homeless, "Old"),
            violation("src/b.rs", Rule::Homeless, "Old"),
            violation("src/b.rs", Rule::Advised, "x"),
        ];
        let baseline = baseline_of(&violations);
        assert_eq!(baseline.accepted, [Accepted { rule: Rule::Homeless, name: "Old".into() }]);
        assert!(judge(&violations, &baseline, &Rules { refuse: [Rule::Homeless].into() }).failing.is_empty());
    }
}
