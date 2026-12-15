//! What the hook tells an agent of the names that an edit adds, beyond the rule that a name
//! breaks: the name in the concepts' own words and whether a declaration bears it already,
//! where each concept that the name touches stands, and the type of another file that bears
//! the name, from a move to the rename that would leave a concept its word.
//!
//! The guidance reads every adapted file of the tree, a parse of each, so the hook asks for it
//! only when an edit adds a name that a verdict names, or an item. The sweep gives none.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::adapter::{self, Declaration, Kind};
use crate::rules::{Context, Rule, Violation};
use crate::store;
use crate::sweep;
use crate::vocabulary::{self, Role, Verdict};

/// The declarations of the tree whose names other code uses: items, fields and variants
/// outside tests, each with its file's path, the edited file's as the edit leaves it.
/// Parameters and locals bear no such name. Each one's reading in the concepts' own words is
/// made once, when the first synonym is looked for.
pub struct Bearers {
    declared: Vec<(String, Declaration)>,
    readings: OnceCell<Vec<Vec<String>>>,
}

/// The file of the store's cache that keeps the bearers of the tree between calls.
const CACHE: &str = "bearers.json";

/// What decides the declarations that a text bears, so that a cache that another build of them
/// wrote is never read: four-loops' version, the sources of the adapter and of this module,
/// whose filter keeps the bearers, and the lock file, which pins tree-sitter's grammar. Taken
/// from the sources, not from the executable, whose time Nix sets to one second past the epoch.
const BUILD: [&str; 4] =
    [env!("CARGO_PKG_VERSION"), include_str!("adapter.rs"), include_str!("guidance.rs"), include_str!("../Cargo.lock")];

/// The bearers that a call parsed, kept for the next: the declarations that bear names in
/// each adapted file, by the digest of its text, with the build of four-loops that read them,
/// which together decide them. Keyed so, the cache is right whichever project or worktree
/// shares it, as `FOUR_LOOPS_CACHE` may make several, though not faster for that.
#[derive(Default, Serialize, Deserialize)]
struct Parsed {
    build: String,
    texts: BTreeMap<String, Vec<Declaration>>,
}

/// An edit as the guidance reads it: the edited file's path, its text and its declarations
/// once the edit is made, and the declarations that the edit adds.
pub struct Edited<'a> {
    pub path: &'a str,
    pub text: &'a str,
    pub after: &'a [Declaration],
    pub added: &'a [&'a Declaration],
}

/// A name in the concepts' own words: each retired name that these verdicts name replaced by
/// its replacement, and each rejected word by the first of its words to use.
fn canonical(name: &str, verdicts: &[Verdict]) -> String {
    let replacements: Vec<(Vec<String>, &str)> = (verdicts.iter())
        .filter_map(|verdict| match verdict {
            Verdict::Retired(retired) => Some((vocabulary::words(&retired.name), retired.replaced_by.as_deref()?)),
            Verdict::Rejected(rejected) | Verdict::Advised(rejected) => {
                Some((rejected.words.clone(), rejected.instead.first()?.as_str()))
            }
        })
        .collect();
    let pairs: Vec<(&[String], &str)> = replacements.iter().map(|(words, by)| (words.as_slice(), *by)).collect();
    vocabulary::renamed(name, &pairs)
}

/// Where a declaration stands, as the guidance names it.
fn place((path, declaration): &(String, Declaration)) -> String {
    format!("`{}` ({}) at {path}:{}", declaration.name, declaration.kind.word(), declaration.line)
}

impl Bearers {
    /// The bearers of the tree, each file that the caller gives read from its path, its text
    /// and its declarations rather than from the disk: the hook gives the edited file as the
    /// edit leaves it, so that a name that the edit replaces bears nothing.
    ///
    /// Every other adapted file is read, but only one whose digest the store's cache does not
    /// hold is parsed. A given file's text goes into the cache as it is, so that the next call
    /// finds an edited file there once the edit is made. The cache is then written
    /// whole, through `store::put`, when its texts differ, which an edit's new text makes so
    /// on nearly every call, and two hooks at once leave the one or the other. A cache that
    /// another `BUILD` wrote, or that does not read, is parsed again, and one that cannot be
    /// written costs the next call a parse.
    pub fn read(context: &Context, given: &[(&str, &str, &[Declaration])]) -> Bearers {
        let bears = |d: &Declaration| !d.test && !matches!(d.kind, Kind::Parameter | Kind::Local);
        let cache = context.stores.root().cache().join(CACHE);
        let build = store::digest(BUILD.concat().as_bytes());
        let cached = (fs::read(&cache).ok())
            .and_then(|bytes| serde_json::from_slice::<Parsed>(&bytes).ok())
            .filter(|cached| cached.build == build)
            .unwrap_or_default();
        let mut parsed = Parsed { build, texts: BTreeMap::new() };
        let given_bearers: Vec<(String, Vec<Declaration>)> = (given.iter())
            .map(|(path, text, declarations)| {
                let bearing: Vec<Declaration> = declarations.iter().filter(|d| bears(d)).cloned().collect();
                parsed.texts.insert(store::digest(text.as_bytes()), bearing.clone());
                ((*path).to_owned(), bearing)
            })
            .collect();
        let paths: Vec<(String, String)> = (sweep::files(context))
            .filter(|(path, _)| !given_bearers.iter().any(|(given, _)| given == path) && context.adapted(path))
            .map(|(path, text)| {
                let digest = store::digest(text.as_bytes());
                let known = cached.texts.get(&digest).cloned();
                let declarations =
                    known.unwrap_or_else(|| adapter::declarations(&text).into_iter().filter(bears).collect());
                parsed.texts.insert(digest.clone(), declarations);
                (path, digest)
            })
            .collect();
        if parsed.texts != cached.texts {
            let written = serde_json::to_vec(&parsed).map_err(std::io::Error::other);
            let root = context.stores.root();
            let _ = fs::create_dir_all(root.cache()).and(written).and_then(|bytes| store::put(&cache, &bytes));
        }
        let others =
            paths.into_iter().map(|(path, digest)| (path, parsed.texts.get(&digest).cloned().unwrap_or_default()));
        let files = others.chain(given_bearers);
        let declared = files.flat_map(|(path, declarations): (String, Vec<Declaration>)| {
            declarations.into_iter().map(move |declaration| (path.clone(), declaration))
        });
        Bearers { declared: declared.collect(), readings: OnceCell::new() }
    }

    /// The bearers, each with its file's path.
    pub fn declarations(&self) -> &[(String, Declaration)] {
        &self.declared
    }

    /// The declarations named `name` exactly that the file at `path` meets: a field `relation`
    /// does not bear a type `Relation`, which Rust keeps apart by its case, and a sibling
    /// domain's declaration, which `Stores::related` tells apart, bears nothing here.
    pub fn bearing<'a>(
        &'a self,
        context: &'a Context,
        path: &'a str,
        name: &'a str,
    ) -> impl Iterator<Item = &'a (String, Declaration)> {
        let homes = context.homing(name);
        (self.declared.iter())
            .filter(move |(at, declaration)| declaration.name == name && context.stores.related(path, at, &homes))
    }

    /// Advice on a name that verdicts name, in a file of these concepts: the name with each
    /// retired name and rejected word replaced, and whether a declaration bears it already;
    /// with the concepts that reject one of its words, which the guidance shows once.
    pub fn renaming<'a>(
        &self,
        context: &'a Context,
        path: &str,
        concepts: &[&str],
        declaration: &Declaration,
    ) -> (Option<String>, Vec<&'a str>) {
        let verdicts = context.vocabulary.judged(&declaration.name, declaration.kind, concepts);
        let renamed = canonical(&declaration.name, &verdicts);
        let borne: Vec<String> = self.bearing(context, path, &renamed).take(3).map(place).collect();
        let changed = !verdicts.is_empty() && vocabulary::words(&renamed) != vocabulary::words(&declaration.name);
        let suggestion = changed.then(|| match borne.as_slice() {
            [] => format!("In the concepts' own words: `{renamed}`, which no declaration bears yet."),
            _ => format!(
                "In the concepts' own words: `{renamed}`, which {} bears already: reuse it, or choose another name.",
                borne.join(", ")
            ),
        });
        let rejecting = (verdicts.iter())
            .filter_map(|verdict| match verdict {
                Verdict::Rejected(rejected) | Verdict::Advised(rejected) => Some(rejected.concept.as_str()),
                Verdict::Retired(_) => None,
            })
            .collect();
        (suggestion, rejecting)
    }

    /// Advice on an added item, in the file at `path`, whose name, in the concepts' own words,
    /// is that of another declaration of its role in the words of its own file's concepts: two
    /// names that the store's words make one, such as `retired_cars` and
    /// `decommissioned_vehicles` where `car` and `retired` are avoided; never a sibling
    /// domain's. A declaration that has that name already is left to `renaming`, which says so.
    pub fn synonyms(
        &self,
        context: &Context,
        path: &str,
        concepts: &[&str],
        declaration: &Declaration,
    ) -> Option<String> {
        let ours =
            canonical(&declaration.name, &context.vocabulary.judged(&declaration.name, declaration.kind, concepts));
        let words = vocabulary::words(&ours);
        let role = Role::of(declaration.kind);
        let readings = self.readings.get_or_init(|| {
            let read = |(at, d): &(String, Declaration)| {
                let verdicts = context.vocabulary.judged(&d.name, d.kind, &context.vocabulary.concepts_of_path(at));
                vocabulary::words(&canonical(&d.name, &verdicts))
            };
            self.declared.iter().map(read).collect()
        });
        let same: Vec<String> = (self.declared.iter().zip(readings))
            .filter(|_| declaration.kind.is_item())
            .filter(|((at, d), reading)| {
                Role::of(d.kind) == role
                    && d.name != declaration.name
                    && vocabulary::words(&d.name) != words
                    && **reading == words
                    && context.stores.related(path, at, &[])
            })
            .take(3)
            .map(|(bearer, _)| place(bearer))
            .collect();
        (!same.is_empty()).then(|| {
            format!(
                "{} reads `{ours}` in the concepts' own words, as this name does: if the two name one thing, keep one.",
                same.join(", ")
            )
        })
    }

    /// A concept as the guidance shows it: its entry, its summary, and where the types of its
    /// home stand, the first four.
    pub fn concept(&self, context: &Context, concept: &str) -> String {
        let about = (context.entry(concept))
            .map_or_else(String::new, |(path, entry)| format!(" ({path}): {}", entry.summary()));
        let homes = context.code.concept.get(concept).map_or(&[][..], |binding| binding.home.as_slice());
        let types =
            homes.iter().filter_map(|home| self.declared.iter().find(|(_, d)| d.kind.is_type() && d.name == *home));
        let places: Vec<String> = types.take(4).map(place).collect();
        let home = if places.is_empty() { String::new() } else { format!(" Its home: {}.", places.join(", ")) };
        format!("{concept}{about}{home}")
    }

    /// Advice on an added type whose name a type of another file bears, a twin that
    /// `Stores::related` makes one: where, and that the sweep would report the two. When the
    /// name is a concept's own and the file one of that concept's, and the other type stands
    /// outside them, the rename of the other that would leave the word to its concept.
    pub fn twins(&self, context: &Context, path: &str, declaration: &Declaration) -> Option<String> {
        let twin = (self.bearing(context, path, &declaration.name))
            .filter(|_| declaration.kind.is_type())
            .find(|(at, d)| at != path && d.kind.is_type())?;
        let home =
            context.vocabulary.home_of(&declaration.name).map(|c| format!(", in the home of {c},")).unwrap_or_default();
        let found = format!(
            "{}{home} is a type already: a home names a type by its name alone, so the sweep would report the two as \
             defined twice. If this edit moves it, remove that one; else reuse it, or name this one for what it is here.",
            place(twin)
        );
        let words = vocabulary::words(&declaration.name);
        let theirs = context.vocabulary.concepts_of_path(&twin.0);
        let owner = (context.vocabulary.concepts_of_path(path).into_iter())
            .find(|concept| vocabulary::words(concept) == words && !theirs.contains(concept));
        let rename = owner.map(|concept| {
            let stem = Path::new(&twin.0).file_stem().map_or(String::new(), |stem| stem.to_string_lossy().into_owned());
            let there = theirs.first().map_or(stem, |c| (*c).to_owned());
            let renamed = vocabulary::renamed(&declaration.name, &[(&words, &format!("{there} {concept}"))]);
            let free = if self.bearing(context, &twin.0, &renamed).next().is_none() { "which no declaration bears yet" } else { "which a declaration bears" };
            format!(
                " `{}` is the name of the concept {concept}, whose files these are: if the type at {}:{} is no {concept}, \
                 renaming it there to `{renamed}`, {free}, would leave the word to its concept.",
                declaration.name, twin.0, twin.1.line
            )
        });
        Some(found + &rename.unwrap_or_default())
    }
}

/// The violations of the names that an edit adds to the file at `path`, guided. A bare
/// rejected word in an item that stands already in another file, by its kind, scope and name,
/// advises rather than refuses, since the edit moves or copies it. Then each added name that a
/// verdict names, and each added item, gets one line of advice when there is more to say, and
/// each concept that rejects a word of them one line, after them.
pub fn guide(context: &Context, edited: &Edited, mut violations: Vec<Violation>) -> Vec<Violation> {
    let path = edited.path;
    let named: Vec<&Declaration> = edited.added.iter().copied().filter(|d| !d.test && !d.fixed).collect();
    if violations.is_empty() && !named.iter().any(|d| d.kind.is_item()) {
        return violations;
    }
    let bearers = Bearers::read(context, &[(edited.path, edited.text, edited.after)]);
    let elsewhere = |d: &Declaration| {
        let key = (d.kind, &d.scope, &d.name);
        bearers.declared.iter().find(|(at, other)| at != path && (other.kind, &other.scope, &other.name) == key)
    };
    for violation in violations.iter_mut().filter(|v| v.rule == Rule::Rejected) {
        let moved = (named.iter())
            .filter(|d| (d.line, &d.name) == (violation.line, &violation.name))
            .find_map(|d| elsewhere(d));
        if let Some((at, other)) = moved {
            violation.rule = Rule::Advised;
            let note = format!(
                " It stands already at {at}:{}, so this edit moves or copies it: rename both when you can.",
                other.line
            );
            violation.message.push_str(&note);
        }
    }
    let concepts = context.vocabulary.concepts_of_path(path);
    let mut rejecting = Vec::new();
    for declaration in named {
        let (renaming, rejected) = bearers.renaming(context, path, &concepts, declaration);
        rejecting.extend(rejected);
        let synonyms = bearers.synonyms(context, path, &concepts, declaration);
        let advice = [renaming, synonyms, bearers.twins(context, path, declaration)];
        let lines: Vec<String> = advice.into_iter().flatten().collect();
        if !lines.is_empty() {
            let (line, name) = (declaration.line, &declaration.name);
            let message = format!("{path}:{line}: `{name}`: {}", lines.join(" "));
            violations.push(Violation { path: path.into(), line, rule: Rule::Advised, name: name.clone(), message });
        }
    }
    rejecting.sort_unstable();
    rejecting.dedup();
    violations.extend(rejecting.into_iter().map(|concept| Violation {
        path: path.into(),
        line: 0,
        rule: Rule::Advised,
        name: concept.into(),
        message: bearers.concept(context, concept),
    }));
    violations
}
