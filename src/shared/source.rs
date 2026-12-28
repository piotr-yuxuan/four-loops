// SPDX-License-Identifier: EUPL-1.2
//! Source files: the language of one, by its name, the syntax tree of its text, and the names at its top
//! level, as `docs/reference/advice.md` says which they are.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use tree_sitter::{InputEdit, Node, Parser, Point, Tree};

/// A language whose sources four-loops reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Language {
    Rust,
    Python,
}

/// What a name names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The file itself.
    File,
    Module,
    Struct,
    Enum,
    Union,
    Trait,
    /// An alias, or in Python a type made by a call.
    Type,
    Class,
    Function,
}

/// A name at the top level of a source, or the source's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    pub kind: Kind,
    pub name: String,
    /// From 1.
    pub line: usize,
    /// The names of a type's fields, or of its variants.
    pub fields: Vec<String>,
}

impl Language {
    /// The language of a file, by the end of its name.
    pub fn of(file: &Path) -> Option<Language> {
        match file.extension()?.to_str()? {
            "rs" => Some(Language::Rust),
            "py" => Some(Language::Python),
            _ => None,
        }
    }

    /// The syntax tree of a text. Of one that does not parse, it holds what could be read.
    pub fn tree(self, text: &str) -> Tree {
        self.parse(text, None)
    }

    /// The names at the top level of a text, in its order, those of tests left out.
    pub fn names(self, text: &str) -> Vec<Name> {
        self.read(&self.tree(text), text)
    }

    /// The names that a text holds after an edit and did not hold before it, each once. The text after is
    /// parsed from the tree of the text before, so that only what the edit touched is parsed again.
    pub fn added(self, before: &str, after: &str) -> Vec<Name> {
        let mut tree = self.tree(before);
        let mut known: BTreeSet<String> = self.read(&tree, before).into_iter().map(|name| name.name).collect();
        // The texts differ between their common start and their common end.
        let mut start = before.bytes().zip(after.bytes()).take_while(|(a, b)| a == b).count();
        while !before.is_char_boundary(start) {
            start -= 1;
        }
        let room = before.len().min(after.len()) - start;
        let mut end = before.bytes().rev().zip(after.bytes().rev()).take(room).take_while(|(a, b)| a == b).count();
        while !before.is_char_boundary(before.len() - end) {
            end -= 1;
        }
        let point = |text: &str, byte: usize| Point {
            row: text[..byte].matches('\n').count(),
            column: byte - text[..byte].rfind('\n').map_or(0, |at| at + 1),
        };
        let (old_end, new_end) = (before.len() - end, after.len() - end);
        tree.edit(&InputEdit {
            start_byte: start,
            old_end_byte: old_end,
            new_end_byte: new_end,
            start_position: point(before, start),
            old_end_position: point(before, old_end),
            new_end_position: point(after, new_end),
        });
        let names = self.read(&self.parse(after, Some(&tree)), after);
        names.into_iter().filter(|name| known.insert(name.name.clone())).collect()
    }

    fn parse(self, text: &str, before: Option<&Tree>) -> Tree {
        let grammar = match self {
            Language::Rust => tree_sitter_rust::LANGUAGE,
            Language::Python => tree_sitter_python::LANGUAGE,
        };
        let mut parser = Parser::new();
        parser.set_language(&grammar.into()).expect("the grammar is of the parser's version");
        parser.parse(text, before).expect("a parser with a language and no deadline gives a tree")
    }

    fn read(self, tree: &Tree, text: &str) -> Vec<Name> {
        let mut names = Vec::new();
        match self {
            Language::Rust => items(tree.root_node(), text, &mut names),
            Language::Python => definitions(tree.root_node(), text, &mut names),
        }
        names
    }
}

impl Kind {
    /// Whether it is a type.
    pub fn is_type(self) -> bool {
        !matches!(self, Kind::File | Kind::Module | Kind::Function)
    }

    /// The word for it in a message.
    pub fn word(self) -> &'static str {
        match self {
            Kind::File => "file",
            Kind::Module => "module",
            Kind::Struct => "struct",
            Kind::Enum => "enum",
            Kind::Union => "union",
            Kind::Trait => "trait",
            Kind::Type => "type",
            Kind::Class => "class",
            Kind::Function => "function",
        }
    }
}

impl Name {
    /// The name of a source file: that of its module. The root of a crate has none.
    pub fn of(file: &Path) -> Option<Name> {
        Language::of(file).filter(|_| !file.ends_with("main.rs") && !file.ends_with("lib.rs"))?;
        let name = module(file).file_name()?.to_str()?.to_owned();
        Some(Name { kind: Kind::File, name, line: 1, fields: Vec::new() })
    }

    /// The name that a node declares in one of its fields, when that is an identifier.
    fn declared(kind: Kind, node: Node, field: &str, text: &str) -> Option<Name> {
        let mut name = node.child_by_field_name(field)?;
        // What follows `type` in Python is a type itself, perhaps with parameters.
        while matches!(name.kind(), "type" | "generic_type") {
            name = name.named_child(0)?;
        }
        if !name.kind().ends_with("identifier") {
            return None;
        }
        let mut fields = Vec::new();
        if let Some(body) = node.child_by_field_name("body").filter(|_| kind.is_type()) {
            for member in body.named_children(&mut body.walk()) {
                let field = match member.kind() {
                    "field_declaration" | "enum_variant" => member.child_by_field_name("name"),
                    "expression_statement" => member.named_child(0).and_then(|child| child.child_by_field_name("left")),
                    _ => None,
                };
                let field = field.filter(|field| field.kind().ends_with("identifier"));
                fields.extend(field.map(|field| text[field.byte_range()].to_owned()));
            }
        }
        let line = name.start_position().row + 1;
        Some(Name { kind, name: text[name.byte_range()].to_owned(), line, fields })
    }
}

/// The folder that a source stands for as a module: its own for `mod.rs` and `__init__.py`, else the one of its name
/// beside it, `src/run` for `src/run.rs`.
pub fn module(file: &Path) -> PathBuf {
    let within = file.ends_with("mod.rs") || file.ends_with("__init__.py");
    if within { file.with_file_name("") } else { file.with_extension("") }
}

/// Whether a file holds tests alone, by its path from the project's root.
pub fn is_test(file: &Path) -> bool {
    let name = file.file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let named = matches!(name, "tests.rs" | "conftest.py")
        || name.ends_with("_test.py")
        || (name.starts_with("test_") && name.ends_with(".py"));
    named || file.parent().is_some_and(|folder| folder.iter().any(|part| part == "tests"))
}

/// The items of Rust whose names are read, and what each is.
const ITEMS: [(&str, Kind); 7] = [
    ("struct_item", Kind::Struct),
    ("enum_item", Kind::Enum),
    ("union_item", Kind::Union),
    ("trait_item", Kind::Trait),
    ("type_item", Kind::Type),
    ("function_item", Kind::Function),
    ("mod_item", Kind::Module),
];

/// The calls that make a type in Python, `JobId = NewType("JobId", str)`.
const TYPE_MAKERS: [&str; 5] = ["NewType", "TypedDict", "NamedTuple", "namedtuple", "Enum"];

/// Reads the names of the items of a file in Rust, or of a module written inside one, but those that a test
/// attribute marks. A module without a body is left to its file.
fn items(parent: Node, text: &str, names: &mut Vec<Name>) {
    let mut test = false;
    for item in parent.named_children(&mut parent.walk()) {
        let marks_test = || marks_test(&text[item.byte_range()]);
        match item.kind() {
            "line_comment" | "block_comment" => {}
            "attribute_item" => test |= marks_test(),
            "inner_attribute_item" if marks_test() => return,
            kind => {
                let declared = ITEMS.iter().find(|(item, _)| *item == kind && !test);
                test = false;
                let Some((_, kind)) = declared else { continue };
                let module = item.child_by_field_name("body").filter(|_| *kind == Kind::Module);
                if *kind != Kind::Module || module.is_some() {
                    names.extend(Name::declared(*kind, item, "name", text));
                }
                if let Some(body) = module {
                    items(body, text, names);
                }
            }
        }
    }
}

/// Whether an attribute makes what it stands on test code: `#[cfg(test)]`, `#[cfg(all(test, unix))]`,
/// `#[test]`, `#[tokio::test]`, `#[rstest]`, `#[test_case(1)]`.
fn marks_test(attribute: &str) -> bool {
    let attribute: String = attribute.split_whitespace().collect();
    let inside = attribute.trim_start_matches(['#', '!', '[']).trim_end_matches(']');
    let (path, arguments) = inside.split_once('(').unwrap_or((inside, ""));
    match path {
        "cfg" => {
            let every = arguments.strip_prefix("all(").unwrap_or(arguments);
            every.split([',', ')']).any(|condition| condition == "test") && !arguments.starts_with("any(")
        }
        _ => matches!(path.rsplit("::").next(), Some("test" | "rstest" | "test_case")),
    }
}

/// Reads the names that a file in Python defines at its root, those under an `if` or a `try` there included.
fn definitions(parent: Node, text: &str, names: &mut Vec<Name>) {
    for node in parent.named_children(&mut parent.walk()) {
        match node.kind() {
            "class_definition" => names.extend(Name::declared(Kind::Class, node, "name", text)),
            "function_definition" => names.extend(Name::declared(Kind::Function, node, "name", text)),
            "type_alias_statement" => names.extend(Name::declared(Kind::Type, node, "left", text)),
            "expression_statement" => {
                let assignment = node.named_child(0).filter(|assignment| makes_type(*assignment, text));
                names.extend(assignment.and_then(|assignment| Name::declared(Kind::Type, assignment, "left", text)));
            }
            "decorated_definition"
            | "if_statement"
            | "elif_clause"
            | "else_clause"
            | "try_statement"
            | "except_clause"
            | "finally_clause"
            | "block" => definitions(node, text, names),
            _ => {}
        }
    }
}

/// Whether an assignment in Python makes a type: annotated `TypeAlias`, or from a call that makes one.
fn makes_type(assignment: Node, text: &str) -> bool {
    let last = |node: Node| text[node.byte_range()].rsplit('.').next().unwrap_or_default().to_owned();
    let annotated = assignment.child_by_field_name("type").is_some_and(|annotation| last(annotation) == "TypeAlias");
    let call = assignment.child_by_field_name("right").filter(|right| right.kind() == "call");
    let maker = call.and_then(|call| call.child_by_field_name("function")).map(last);
    annotated || maker.is_some_and(|maker| TYPE_MAKERS.contains(&maker.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_language_is_told_by_the_name_of_the_file() {
        for (file, language) in [
            ("src/run/mod.rs", Some(Language::Rust)),
            ("gallery/run/__init__.py", Some(Language::Python)),
            ("src/run/CONCEPT.md", None),
            ("Makefile", None),
        ] {
            assert_eq!(Language::of(Path::new(file)), language, "{file}");
        }
    }

    #[test]
    fn each_language_is_read_by_its_own_grammar() {
        for (language, text) in [(Language::Rust, "use crate::run;\n"), (Language::Python, "from gallery import run\n")]
        {
            assert!(!language.tree(text).root_node().has_error(), "{language:?}");
        }
        assert!(Language::Python.tree("use crate::run;\n").root_node().has_error());
    }

    /// The names of a text, each as its word and its name.
    fn names(language: Language, text: &str) -> Vec<String> {
        language.names(text).iter().map(|name| format!("{} {}", name.kind.word(), name.name)).collect()
    }

    const RUST: &str = r#"//! A module.
pub struct Relation<T: Clone> { name: T, row_count: u8 }
pub(crate) enum Shape { Dot, Box { width: u8 } }
union Bits { whole: u8 }
type Alias = u8;
pub trait Reads { fn reads(&self); }
impl<T: Clone> Relation<T> { pub fn read(text: &str) -> Self { struct Inner; todo!() } }
impl std::fmt::Display for Relation<u8> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { Ok(()) }
}
const LIMIT: usize = 3;
static NAME: &str = "x";
macro_rules! row { () => {} }
mod nested { pub fn deep() { let local = 1; } }
mod elsewhere;
#[cfg(test)]
/// What tests share.
#[allow(dead_code)]
mod tests { struct Fixture; }
#[tokio::test]
async fn alone() {}
#[cfg(not(test))]
fn real() {}
"#;

    #[test]
    fn the_names_of_a_source_in_rust_are_those_at_its_top_level() {
        let expected = [
            "struct Relation",
            "enum Shape",
            "union Bits",
            "type Alias",
            "trait Reads",
            "module nested",
            "function deep",
            "function real",
        ];
        assert_eq!(names(Language::Rust, RUST), expected);
        let read = Language::Rust.names(RUST);
        assert_eq!((read[0].line, read[0].fields.join(" ")), (2, "name row_count".into()));
        assert_eq!(read[1].fields, ["Dot", "Box"]);
        assert!(names(Language::Rust, "#![cfg(test)]\nstruct Fixture;\n").is_empty());
        assert_eq!(names(Language::Rust, "#![allow(dead_code)]\nstruct Kept;\n"), ["struct Kept"]);
        assert_eq!(names(Language::Rust, "struct Before;\nfn broken( { let x = ; }\n")[0], "struct Before");
    }

    #[test]
    fn a_test_attribute_is_told_from_others() {
        for (attribute, test) in [
            ("#[cfg(test)]", true),
            ("#[cfg(all(unix, test))]", true),
            ("#[test]", true),
            ("#[tokio::test(flavor = \"multi_thread\")]", true),
            ("#[rstest]", true),
            ("#[test_case(1, 2)]", true),
            ("#[cfg(not(test))]", false),
            ("#[cfg(any(test, unix))]", false),
            ("#[cfg(feature = \"test\")]", false),
            ("#[derive(Debug)]", false),
        ] {
            assert_eq!(marks_test(attribute), test, "{attribute}");
        }
    }

    #[test]
    fn the_names_of_a_source_in_python_are_those_at_its_root() {
        let text = r#"
import enum
JobId = NewType("JobId", str)
Point = collections.namedtuple("Point", "x y")
Color = enum.Enum("Color", "red")
Path: typing.TypeAlias = str
type Table[T] = list[T]
LIMIT = 3
count: int = f(3)
__all__ = ["Run"]
@dataclass
class Run:
    work: str
    ended = None
    def finish(self): pass
    class Inner: pass
def start():
    class Local: pass
if TYPE_CHECKING:
    class Early: pass
elif later:
    def late(): pass
else:
    def never(): pass
try:
    from fast import parse
except ImportError:
    def parse(): pass
finally:
    def last(): pass
"#;
        let expected = [
            "type JobId",
            "type Point",
            "type Color",
            "type Path",
            "type Table",
            "class Run",
            "function start",
            "class Early",
            "function late",
            "function never",
            "function parse",
            "function last",
        ];
        assert_eq!(names(Language::Python, text), expected);
        assert_eq!(Language::Python.names(text)[5].fields, ["work", "ended"]);
    }

    #[test]
    fn a_file_bears_its_own_name_or_that_of_its_folder() {
        for (file, name) in [
            ("src/importing/session.rs", Some("session")),
            ("src/run/mod.rs", Some("run")),
            ("gallery/run/__init__.py", Some("run")),
            ("gallery/main.py", Some("main")),
            ("gallery/mod.py", Some("mod")),
            ("src/main.rs", None),
            ("src/lib.rs", None),
            ("mod.rs", None),
            ("src/run/CONCEPT.md", None),
        ] {
            assert_eq!(Name::of(Path::new(file)).map(|name| name.name).as_deref(), name, "{file}");
        }
    }

    #[test]
    fn a_file_of_tests_is_told_by_its_path() {
        for (file, test) in [
            ("src/wall/tests.rs", true),
            ("tests/common/mod.rs", true),
            ("gallery/test_run.py", true),
            ("gallery/run_test.py", true),
            ("gallery/conftest.py", true),
            ("gallery/tests/helpers.py", true),
            ("src/latest.rs", false),
            ("src/test_run.rs", false),
            ("gallery/contests.py", false),
        ] {
            assert_eq!(is_test(Path::new(file)), test, "{file}");
        }
    }

    #[test]
    fn a_name_is_added_when_the_text_did_not_hold_it() {
        let rust = "struct A;\nfn f() {}\n";
        for (language, before, after, added) in [
            (Language::Rust, rust, "fn f() {}\nstruct B;\nstruct A;\nmod m { struct A; }\n", "B m"),
            (Language::Rust, rust, "enum A {}\n", ""),
            (Language::Rust, rust, rust, ""),
            (Language::Rust, "", rust, "A f"),
            (Language::Rust, rust, "", ""),
            (Language::Rust, "// \u{e9}\nstruct A;\n", "// \u{e8}\nstruct B;\n", "B"),
            (Language::Rust, "#[cfg(test)]\nstruct A;\n", "struct A;\n", "A"),
            (Language::Python, "", "@overload\ndef f(a): ...\ndef f(a, b): ...\n", "f"),
        ] {
            let found: Vec<String> = language.added(before, after).into_iter().map(|name| name.name).collect();
            assert_eq!(found.join(" "), added, "{before:?} then {after:?}");
        }
    }

    #[test]
    fn an_edit_reads_as_a_fresh_parse_does() {
        for (from, to) in [
            ("union Bits", "union Bytes"),
            ("impl<T: Clone> Relation<T> {", "impl<T: Clone> Row<T> {"),
            ("mod nested { pub fn deep() {", "mod nested { pub fn deeper() {"),
            ("#[cfg(not(test))]\n", ""),
            ("#[tokio::test]\n", ""),
            ("type Alias = u8;", "/* type Alias = u8;"),
        ] {
            let after = RUST.replacen(from, to, 1);
            let before = names(Language::Rust, RUST);
            let fresh = Language::Rust.names(&after);
            let fresh =
                fresh.iter().filter(|name| !before.iter().any(|known| known.ends_with(&format!(" {}", name.name))));
            assert_eq!(Language::Rust.added(RUST, &after), fresh.cloned().collect::<Vec<_>>(), "{to}");
        }
    }

    #[test]
    fn an_edit_within_a_character_or_at_the_end_reads_as_a_fresh_parse_does() {
        for (before, after) in [
            // In UTF-8, the characters that differ begin with the same byte, then end with the same one.
            ("struct Caf\u{d7}s;\n", "struct Caf\u{e9}s;\n"),
            ("struct A;\u{e9}fn f() {}if a:\n", "struct A;\u{a9}fn f() {}if a:\n"),
            // What is added ends as the text before it does.
            ("fn f() {}", "fn f() {}enum C { D }"),
            // The two texts end otherwise.
            ("*/ fn f() {}#[test]\n struct B;", "\u{d7}*/ fn f() {}#[test]\n struct B;\n"),
        ] {
            let held = Language::Rust.names(before);
            let fresh = Language::Rust.names(after).into_iter();
            let fresh: Vec<Name> = fresh.filter(|name| !held.iter().any(|held| held.name == name.name)).collect();
            assert_eq!(Language::Rust.added(before, after), fresh, "{before:?} then {after:?}");
        }
    }
}
