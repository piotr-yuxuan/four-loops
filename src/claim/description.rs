//! The specification as the runner describes it: its declarations with their source spans and
//! the names they reference, the annotations that four-loops reads in its comments, the
//! fragments that entries translate, and what no entry covers yet.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::store::digest;
use crate::translation::{self, Entry, Tier};
use crate::vocabulary;

/// Where a declaration sits: a file and a range of lines and columns, from 1, inclusive.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
pub struct Span {
    pub file: String,
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Sig {
    pub name: String,
    pub span: Span,
    #[serde(rename = "abstract")]
    pub is_abstract: bool,
    /// `one`, `lone`, `some` or `set`.
    pub multiplicity: String,
    pub var: bool,
    /// Declared with `in` rather than `extends`.
    pub subset: bool,
    pub parents: Vec<String>,
    pub fields: Vec<Field>,
    pub refs: Vec<String>,
}

impl Sig {
    /// Whether the signature is one atom of an enumeration: a `one sig` that extends an
    /// abstract signature. Its parent's entry covers it, and it is never empty.
    pub fn enumerated(&self, sigs: &[Sig]) -> bool {
        self.multiplicity == "one"
            && self.parents.iter().any(|parent| sigs.iter().any(|sig| &sig.name == parent && sig.is_abstract))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Field {
    /// `Sig.field`.
    pub name: String,
    pub span: Span,
    /// The field's type as Alloy prints it, such as `{this/Write->this/Relation}`.
    #[serde(rename = "type")]
    pub kind: String,
    pub var: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Function {
    pub name: String,
    pub span: Span,
    pub pred: bool,
    pub params: usize,
    /// The type of a function's value; none for a predicate.
    #[serde(default)]
    pub returns: Option<String>,
    pub refs: Vec<String>,
}

/// A fact or an assertion.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Paragraph {
    pub name: String,
    pub span: Span,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct CommandInfo {
    pub label: String,
    pub check: bool,
    /// Alloy's `expect`: 1 for an instance, 0 for none, -1 when not given.
    pub expects: i32,
    pub span: Span,
}

/// What the runner says of a parsed specification.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Description {
    /// The specification's own files, absolute; library modules left out.
    pub files: Vec<String>,
    /// Whether the specification, or a module it opens, declares a variable signature or field.
    #[serde(default)]
    pub temporal: bool,
    pub sigs: Vec<Sig>,
    pub functions: Vec<Function>,
    pub facts: Vec<Paragraph>,
    pub assertions: Vec<Paragraph>,
    pub commands: Vec<CommandInfo>,
}

/// An annotation of a declaration: a comment line `--@ key: value` (or `//@`) in the
/// comments right above it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Annotation {
    pub key: String,
    pub value: String,
}

/// The namespace of the annotations that four-loops reads, so that they never clash with
/// another tool's: `--@ four-loops/decision: R12`.
pub const NAMESPACE: &str = "four-loops/";

/// The names that four-loops reads in its namespace: `domains` names the domains that a fact
/// or an assertion of a file of ties ties together.
pub const NAMES: [&str; 3] = ["decision", "aux", "domains"];

/// The names that four-loops also reads without the namespace, as stores written before it
/// do, for a while: `--@ decision: R12`, `--@ aux`. Frozen: a name added to `NAMES` later
/// has no short form, since no store wrote it before the namespace.
pub const SHORT: [&str; 2] = ["decision", "aux"];

impl Annotation {
    /// Whether the annotation is four-loops' `name`, in its namespace or in its short form.
    pub fn is(&self, name: &str) -> bool {
        self.key.strip_prefix(NAMESPACE) == Some(name) || (self.key == name && SHORT.contains(&name))
    }

    /// The annotation of a line of a text, `--@ key: value` or `//@ key: value`, or None for a
    /// line that is none.
    pub fn read(line: &str) -> Option<Annotation> {
        let line = line.trim();
        let annotation = line.strip_prefix("--@").or_else(|| line.strip_prefix("//@"))?;
        let (key, value) = annotation.split_once(':').unwrap_or((annotation, ""));
        Some(Annotation { key: key.trim().to_owned(), value: value.trim().to_owned() })
    }
}

/// The annotations right above a line of a text: the comment lines that touch it, read
/// upwards until a line that is not a comment.
pub fn annotations(text: &str, line: usize) -> Vec<Annotation> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for index in (0..line.saturating_sub(1).min(lines.len())).rev() {
        let line = lines[index].trim();
        if !line.starts_with("--") && !line.starts_with("//") {
            break;
        }
        found.extend(Annotation::read(line));
    }
    found.reverse();
    found
}

/// A text of Alloy without its comments and with its layout folded to single spaces: what a
/// declaration means, so that an annotation or a new line breaks no translation and is no
/// change by meaning.
pub fn canonical(text: &str) -> String {
    let mut kept = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        let next = ["--", "//", "/*"].iter().filter_map(|mark| rest.find(mark).map(|at| (at, *mark))).min();
        let Some((at, mark)) = next else {
            kept.push_str(rest);
            break;
        };
        kept.push_str(&rest[..at]);
        let end = if mark == "/*" {
            rest[at..].find("*/").map(|e| at + e + 2)
        } else {
            rest[at..].find('\n').map(|e| at + e)
        };
        rest = &rest[end.unwrap_or(rest.len())..];
    }
    kept.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Where a span lies in its file's text, in bytes.
fn range(text: &str, span: &Span) -> std::ops::Range<usize> {
    let starts: Vec<usize> = std::iter::once(0).chain(text.match_indices('\n').map(|(at, _)| at + 1)).collect();
    let offset = |line: usize, column: usize| {
        let start = starts.get(line.saturating_sub(1)).copied().unwrap_or(text.len());
        let rest = &text[start..];
        start + rest.char_indices().nth(column.saturating_sub(1)).map_or(rest.len(), |(at, _)| at)
    };
    let (from, to) = (offset(span.line, span.column), offset(span.end_line, span.end_column + 1));
    from..to.max(from)
}

/// The text of a span, from its file's text.
pub fn excerpt<'a>(text: &'a str, span: &Span) -> &'a str {
    text.get(range(text, span)).unwrap_or("")
}

/// What a file's text says between the spans of its declarations, by meaning: its commands, macros
/// and `open` lines, and any word before a declaration that its span leaves out. The braces, and
/// the keyword and the name, that a fact's or an assertion's span leaves out go.
pub fn between(text: &str, spans: &[Span]) -> Vec<String> {
    let mut ranges: Vec<_> = spans.iter().map(|span| range(text, span)).collect();
    ranges.sort_by_key(|range| range.start);
    ranges.push(text.len()..text.len());
    let (mut said, mut at) = (Vec::new(), 0);
    for range in ranges {
        let gap = canonical(text.get(at..range.start).unwrap_or(""));
        at = at.max(range.end);
        let mut words: Vec<&str> = gap.trim_start_matches(['}', ' ']).trim_end_matches(['{', ' ']).split(' ').collect();
        let keyword = words.iter().rev().take(2).position(|word| ["fact", "assert"].contains(word));
        words.truncate(words.len() - keyword.map_or(0, |back| back + 1));
        said.extend((!words.concat().is_empty()).then(|| words.join(" ")));
    }
    said
}

impl Description {
    /// The declarations that an entry may translate, by name, with their spans.
    pub fn declarations(&self) -> BTreeMap<&str, &Span> {
        let sigs = self.sigs.iter().map(|sig| (sig.name.as_str(), &sig.span));
        let fields = self.sigs.iter().flat_map(|sig| sig.fields.iter().map(|field| (field.name.as_str(), &field.span)));
        let functions = self.functions.iter().map(|function| (function.name.as_str(), &function.span));
        sigs.chain(fields).chain(functions).collect()
    }

    /// The fragment that an entry translates, as one digest of its excerpts, sorted: where its
    /// declarations sit, in one file or several, does not change it.
    pub fn fragment(&self, names: &[String], texts: &BTreeMap<String, String>) -> Result<String, String> {
        let mut excerpts = self.excerpts(names, texts)?;
        excerpts.sort();
        Ok(digest(excerpts.iter().map(|excerpt| format!("{excerpt}\n")).collect::<String>().as_bytes()))
    }

    /// The excerpts of the fragment that an entry translates, by meaning, in the order of
    /// their spans: the text of each declaration it names (a signature with its fields) and
    /// of every fact and assertion that references one of them. `texts` gives each file's
    /// text.
    pub fn excerpts(&self, names: &[String], texts: &BTreeMap<String, String>) -> Result<Vec<String>, String> {
        let declarations = self.declarations();
        let mut subjects: BTreeSet<String> = names.iter().cloned().collect();
        for sig in self.sigs.iter().filter(|sig| names.contains(&sig.name)) {
            subjects.extend(sig.fields.iter().map(|field| field.name.clone()));
        }
        let mut spans: BTreeSet<Span> = BTreeSet::new();
        for name in names {
            let span = declarations.get(name.as_str()).ok_or(format!("the specification declares no `{name}`"))?;
            // A signature's span starts at its name: its qualifiers, such as `one`, start the line.
            let whole = self.sigs.iter().any(|sig| sig.name == *name);
            spans.insert(Span { column: if whole { 1 } else { span.column }, ..(*span).clone() });
        }
        let paragraphs = self.facts.iter().chain(&self.assertions);
        spans.extend(paragraphs.filter(|p| p.refs.iter().any(|r| subjects.contains(r))).map(|p| p.span.clone()));
        let read = |span: &Span| {
            let file = texts.get(&span.file).ok_or(format!("the text of {} was not read", span.file))?;
            Ok(canonical(excerpt(file, span)))
        };
        spans.iter().map(read).collect()
    }

    /// The signatures and parameterless functions that an entry must cover: every one but
    /// enumeration atoms and declarations annotated `--@ four-loops/aux`.
    pub fn concepts(&self, texts: &BTreeMap<String, String>) -> Vec<&str> {
        let aux = |span: &Span| {
            let text = texts.get(&span.file).map(String::as_str).unwrap_or("");
            annotations(text, span.line).iter().any(|a| a.is("aux"))
        };
        let sigs =
            self.sigs.iter().filter(|sig| !sig.enumerated(&self.sigs) && !aux(&sig.span)).map(|sig| sig.name.as_str());
        let functions =
            self.functions.iter().filter(|f| !f.pred && f.params == 0 && !aux(&f.span)).map(|f| f.name.as_str());
        sigs.chain(functions).collect()
    }
}

/// A finding of the coverage of the specification by its entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Coverage {
    /// A concept of the specification that no entry translates.
    Untranslated(String),
    /// An entry that names a declaration the specification lacks.
    Unknown { entry: String, name: String },
    /// An entry whose tier does not fit what it translates: a derived term is a function.
    Tier { entry: String, name: String },
    /// An entry whose recorded digest is not its fragment's: redraft it, then approve it.
    Stale { entry: String },
    /// An entry never approved: it records no digest.
    Unapproved { entry: String },
    /// An entry whose fragment could not be read.
    Unreadable { entry: String, reason: String },
    /// An entry that translates a signature or a function that another file than its pair's
    /// declares: advice, never a failure.
    Elsewhere { entry: String, name: String, file: String },
}

/// The stem of a file of the specification, `loan` for `/p/.concepts/loan.als`.
fn file_stem(file: &str) -> &str {
    Path::new(file).file_stem().and_then(|stem| stem.to_str()).unwrap_or(file)
}

/// The advice for an entry whose body never names some of the named facts and assertions of
/// its pair's file, so that each rule that the entry restates cites what states it; None when
/// it names them all. Alloy's own names, such as `fact$2`, are left out.
pub fn citations(description: &Description, path: &str, entry: &Entry) -> Option<String> {
    let stem = translation::stem(path);
    let named: BTreeSet<&str> = vocabulary::identifiers(&entry.body).collect();
    let rules = description.facts.iter().chain(&description.assertions).filter(|p| file_stem(&p.span.file) == stem);
    let uncited: Vec<&str> =
        rules.map(|p| p.name.as_str()).filter(|name| !name.contains('$') && !named.contains(name)).collect();
    (!uncited.is_empty()).then(|| {
        format!(
            "advice: {path} does not name {}, of {stem}.als: cite each where the entry restates it",
            uncited.join(", ")
        )
    })
}

/// What the entries leave uncovered or out of step, given each file's text.
pub fn coverage(
    description: &Description,
    entries: &[(String, Entry)],
    texts: &BTreeMap<String, String>,
) -> Vec<Coverage> {
    let declarations = description.declarations();
    let translated: BTreeSet<&str> =
        entries.iter().flat_map(|(_, e)| e.front.alloy.iter().map(String::as_str)).collect();
    let mut findings: Vec<Coverage> = description
        .concepts(texts)
        .into_iter()
        .filter(|concept| !translated.contains(concept))
        .map(|concept| Coverage::Untranslated(concept.to_owned()))
        .collect();
    let functions: BTreeSet<&str> = description.functions.iter().map(|f| f.name.as_str()).collect();
    let sigs: BTreeSet<&str> = description.sigs.iter().map(|s| s.name.as_str()).collect();
    for (path, entry) in entries.iter().filter(|(_, entry)| !entry.provisional()) {
        let own = |name: &&String| functions.contains(name.as_str()) || sigs.contains(name.as_str());
        let elsewhere = (entry.front.alloy.iter().filter(own))
            .filter_map(|name| declarations.get(name.as_str()).map(|span| (name, file_stem(&span.file))))
            .filter(|(_, file)| *file != translation::stem(path));
        findings.extend(elsewhere.map(|(name, file)| Coverage::Elsewhere {
            entry: path.clone(),
            name: name.clone(),
            file: format!("{file}.als"),
        }));
        let unknown: Vec<&String> =
            entry.front.alloy.iter().filter(|name| !declarations.contains_key(name.as_str())).collect();
        for name in &unknown {
            findings.push(Coverage::Unknown { entry: path.clone(), name: (*name).clone() });
        }
        if entry.front.tier == Tier::Derived {
            let not_functions = entry.front.alloy.iter().filter(|name| !functions.contains(name.as_str()));
            findings.extend(not_functions.map(|name| Coverage::Tier { entry: path.clone(), name: name.clone() }));
        }
        if !unknown.is_empty() {
            continue;
        }
        let fragment = match description.fragment(&entry.front.alloy, texts) {
            Ok(fragment) => fragment,
            Err(reason) => {
                findings.push(Coverage::Unreadable { entry: path.clone(), reason });
                continue;
            }
        };
        match &entry.front.digest {
            None => findings.push(Coverage::Unapproved { entry: path.clone() }),
            Some(recorded) if *recorded != fragment => findings.push(Coverage::Stale { entry: path.clone() }),
            Some(_) => {}
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str =
        "module m\n\n-- A thing.\n--@ decision: R1\nsig A { f: set B }\n\n--@ aux\nsig B {}\n\nfact F { some A }\n";

    fn span(line: usize, column: usize, end_line: usize, end_column: usize) -> Span {
        Span { file: "/s/m.als".into(), line, column, end_line, end_column }
    }

    fn description() -> Description {
        let field = Field { name: "A.f".into(), span: span(5, 9, 5, 17), kind: "{this/A->this/B}".into(), var: false };
        let sig = |name: &str, span: Span, fields: Vec<Field>| Sig {
            name: name.into(),
            span,
            is_abstract: false,
            multiplicity: "set".into(),
            var: false,
            subset: false,
            parents: vec!["univ".into()],
            fields,
            refs: vec![],
        };
        Description {
            files: vec!["/s/m.als".into()],
            temporal: false,
            sigs: vec![sig("A", span(5, 1, 5, 18), vec![field]), sig("B", span(8, 1, 8, 8), vec![])],
            functions: vec![],
            facts: vec![Paragraph { name: "F".into(), span: span(10, 1, 10, 17), refs: vec!["A".into()] }],
            assertions: vec![],
            commands: vec![],
        }
    }

    fn texts() -> BTreeMap<String, String> {
        BTreeMap::from([("/s/m.als".to_owned(), TEXT.to_owned())])
    }

    #[test]
    fn annotations_are_the_comment_lines_right_above() {
        assert_eq!(annotations(TEXT, 5), [Annotation { key: "decision".into(), value: "R1".into() }]);
        assert_eq!(annotations(TEXT, 8), [Annotation { key: "aux".into(), value: String::new() }]);
        assert!(annotations(TEXT, 10).is_empty());
    }

    #[test]
    fn an_annotation_is_read_in_the_namespace_and_in_its_short_form() {
        let annotation = |key: &str| Annotation { key: key.into(), value: String::new() };
        for (key, name) in
            [("four-loops/decision", "decision"), ("decision", "decision"), ("four-loops/aux", "aux"), ("aux", "aux")]
        {
            assert!(annotation(key).is(name), "{key} is {name}");
        }
        for (key, name) in
            [("other/decision", "decision"), ("four-loops/decisions", "decision"), ("domains", "domains")]
        {
            assert!(!annotation(key).is(name), "{key} is not {name}");
        }
        assert!(!annotation("four-loops/aux").is("decision"));
    }

    #[test]
    fn an_excerpt_is_the_text_of_its_span() {
        assert_eq!(excerpt(TEXT, &span(5, 1, 5, 18)), "sig A { f: set B }");
        assert_eq!(excerpt(TEXT, &span(10, 1, 10, 17)), "fact F { some A }");
    }

    #[test]
    fn a_fragment_changes_with_its_declaration_and_with_a_fact_that_names_it() {
        let description = description();
        let before = description.fragment(&["A".into()], &texts()).unwrap();
        let mut changed = texts();
        changed.insert("/s/m.als".into(), TEXT.replace("fact F { some A }", "fact F { lone A }"));
        assert_ne!(description.fragment(&["A".into()], &changed).unwrap(), before);
        assert!(description.fragment(&["Z".into()], &texts()).is_err());
        let mut commented = texts();
        commented.insert("/s/m.als".into(), TEXT.replace("fact F { some A }", "fact F {  some A -- why\n}"));
        let span = |end_line, end_column| Span { file: "/s/m.als".into(), line: 10, column: 1, end_line, end_column };
        let mut moved = description.clone();
        moved.facts[0].span = span(11, 1);
        assert_eq!(moved.fragment(&["A".into()], &commented).unwrap(), before);
    }

    #[test]
    fn a_fragment_does_not_depend_on_where_its_declarations_sit() {
        let description = description();
        let one = description.fragment(&["A".into()], &texts()).unwrap();
        // The fact moved to a file of its own, above the signature: the same fragment.
        let mut moved = description.clone();
        moved.facts[0].span = Span { file: "/s/f.als".into(), line: 1, column: 1, end_line: 1, end_column: 17 };
        let mut two = texts();
        two.insert("/s/f.als".into(), "fact F { some A }\n".into());
        assert_eq!(moved.fragment(&["A".into()], &two).unwrap(), one);
    }

    #[test]
    fn coverage_finds_untranslated_unknown_and_stale_entries() {
        let description = description();
        let entry = |alloy: &str, digest: Option<String>| {
            Entry::read(&format!("+++\nconcept = \"c\"\ntier = \"kernel\"\nalloy = [\"{alloy}\"]\n+++\nx\n")).map(
                |mut e| {
                    e.front.digest = digest;
                    e
                },
            )
        };
        assert_eq!(coverage(&description, &[], &texts()), [Coverage::Untranslated("A".into())]);
        let fresh = description.fragment(&["A".into()], &texts()).unwrap();
        let entries = [("m.en-GB.md".to_owned(), entry("A", Some(fresh.clone())).unwrap())];
        assert!(coverage(&description, &entries, &texts()).is_empty());
        let stale = [("m.en-GB.md".to_owned(), entry("A", Some("sha256:0".into())).unwrap())];
        assert_eq!(coverage(&description, &stale, &texts()), [Coverage::Stale { entry: "m.en-GB.md".into() }]);
        // A's own file is `m.als`: an entry of another stem is told to move it there.
        let elsewhere = [("a.en-GB.md".to_owned(), entry("A", Some(fresh)).unwrap())];
        let moved = Coverage::Elsewhere { entry: "a.en-GB.md".into(), name: "A".into(), file: "m.als".into() };
        assert_eq!(coverage(&description, &elsewhere, &texts()), [moved]);
        let unknown = [("z.en-GB.md".to_owned(), entry("Z", None).unwrap())];
        let findings = coverage(&description, &unknown, &texts());
        assert!(findings.contains(&Coverage::Unknown { entry: "z.en-GB.md".into(), name: "Z".into() }));
    }
}
