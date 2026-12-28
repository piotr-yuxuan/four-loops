// SPDX-License-Identifier: EUPL-1.2
//! Source files: the language of one, by its name, the syntax tree of its text, and the names at its top
//! level, as `docs/reference/advice.md` says which they are.

pub mod clojure;
mod python;
mod rust;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use tree_sitter::{InputEdit, Node, Parser, Point, Tree};

/// A language whose sources four-loops reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Language {
    Rust,
    Python,
    /// `four-loops init` offers it once it has an example to give.
    #[value(skip)]
    Clojure,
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
    /// An alias; in Python, a type made by a call; in Clojure, a `deftype` or a schema.
    Type,
    Class,
    Record,
    Protocol,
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
            "clj" | "cljc" | "cljs" | "bb" => Some(Language::Clojure),
            _ => None,
        }
    }

    /// The file by which a folder is a module itself; none in Clojure, where a folder is none.
    pub fn inside(self) -> Option<&'static str> {
        match self {
            Language::Rust => Some("mod.rs"),
            Language::Python => Some("__init__.py"),
            Language::Clojure => None,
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
            Language::Clojure => tree_sitter_clojure_orchard::LANGUAGE,
        };
        let mut parser = Parser::new();
        parser.set_language(&grammar.into()).expect("the grammar is of the parser's version");
        parser.parse(text, before).expect("a parser with a language and no deadline gives a tree")
    }

    fn read(self, tree: &Tree, text: &str) -> Vec<Name> {
        let mut names = Vec::new();
        match self {
            Language::Rust => rust::items(tree.root_node(), text, &mut names),
            Language::Python => python::definitions(tree.root_node(), text, &mut names),
            Language::Clojure => clojure::definitions(clojure::top(tree.root_node()), text, &mut names),
        }
        names
    }
}

impl Kind {
    /// Whether it is a type.
    pub fn is_type(self) -> bool {
        match self {
            Kind::Struct | Kind::Enum | Kind::Union | Kind::Trait | Kind::Type | Kind::Class => true,
            Kind::Record | Kind::Protocol => true,
            Kind::File | Kind::Module | Kind::Function => false,
        }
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
            Kind::Record => "record",
            Kind::Protocol => "protocol",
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

    /// The name that a node of a text is, when that is an identifier, with those of its fields.
    fn read(kind: Kind, name: Node, fields: Vec<Node>, text: &str) -> Option<Name> {
        let is_name =
            |node: Node| node.kind().ends_with("identifier") || ["sym_name", "kwd_name"].contains(&node.kind());
        let words = |node: Node| is_name(node).then(|| text[node.byte_range()].to_owned());
        Some(Name {
            kind,
            name: words(name)?,
            line: name.start_position().row + 1,
            fields: fields.into_iter().filter_map(words).collect(),
        })
    }
}

/// The folder that a source stands for as a module: its own for `mod.rs` and `__init__.py`, else the one of its name
/// beside it, `src/run` for `src/run.rs`.
pub fn module(file: &Path) -> PathBuf {
    let within = Language::of(file).and_then(Language::inside).is_some_and(|inside| file.ends_with(inside));
    if within { file.with_file_name("") } else { file.with_extension("") }
}

/// Whether a file holds tests alone, by its path from the project's root.
pub fn is_test(file: &Path) -> bool {
    let name = file.file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let below = |folder: &str| file.parent().is_some_and(|parent| parent.iter().any(|part| part == folder));
    let named = match Language::of(file) {
        Some(Language::Rust) => name == "tests.rs",
        Some(Language::Python) => name == "conftest.py" || name.ends_with("_test.py") || name.starts_with("test_"),
        Some(Language::Clojure) => {
            name.rsplit_once('.').is_some_and(|(stem, _)| stem.ends_with("_test")) || below("test")
        }
        None => false,
    };
    named || below("tests")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_language_is_told_by_the_name_of_the_file() {
        for (file, language) in [
            ("src/run/mod.rs", Some(Language::Rust)),
            ("gallery/run/__init__.py", Some(Language::Python)),
            ("src/gallery/run.clj", Some(Language::Clojure)),
            ("src/gallery/run.cljc", Some(Language::Clojure)),
            ("src/gallery/run.cljs", Some(Language::Clojure)),
            ("scripts/run.bb", Some(Language::Clojure)),
            ("deps.edn", None),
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
        assert!(!Language::Clojure.tree("(ns gallery.run)\n").root_node().has_error());
        assert!(Language::Clojure.tree("(ns gallery.run\n").root_node().has_error());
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
            assert_eq!(rust::marks_test(attribute), test, "{attribute}");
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
    fn the_names_of_a_source_in_clojure_are_those_at_its_top_level() {
        let text = r#"(ns groceries.order)
(defrecord Payment [^String method paid-at])
(deftype Secret [value])
(defprotocol Pays (pay [this order]))
(s/defschema receipt {:id s/Str})
(s/defrecord Stamp [at :- s/Inst, by :- s/Str])
(def OrderLine "A line." [:map {:closed true} [:product :string] [:how-many [:maybe [:map [:deep :int]]]]])
(def Sent (m/schema [:and [:map [:at :time]] [:fn known]]))
(def ^:private Hidden [:enum 1 2])
(def limit 3) (def LIMIT 3) (def DEFAULT-LINE 3) (def Max-lines 3) (def Py_FLAGS_x 1) (def X 1)
(defonce Once 1)
(defn place "Places." [items] (defn deep [] 1))
(defn- check [order] order)
(defmacro with-order [& body] `(defn inner [] ~@body))
(defmulti told :kind)
(defmethod told :paid [_] 1)
(s/def ::order map?)
(declare later)
#?(:clj (defn on-the-jvm []) :cljs (defn in-a-browser []))
#?@(:clj [(defn spliced [])])
(let [rate 2] (defn at-rate [] rate))
(do (when true (def Within [:map])))
(with-test (defn tried []) (is (= 1 1)))
(comment (defn thrown []))
#_(defn away [])
(deftest an-order-is-paid (defn inside []))
(defroutes routes)
"#;
        let expected = [
            "record Payment",
            "type Secret",
            "protocol Pays",
            "type receipt",
            "record Stamp",
            "type OrderLine",
            "type Sent",
            "type Hidden",
            "function place",
            "function check",
            "function with-order",
            "function told",
            "function on-the-jvm",
            "function in-a-browser",
            "function spliced",
            "function at-rate",
            "type Within",
            "function tried",
        ];
        assert_eq!(names(Language::Clojure, text), expected);
        let read = Language::Clojure.names(text);
        let fields: Vec<String> = read[..8].iter().map(|name| name.fields.join(" ")).collect();
        assert_eq!(fields, ["method paid-at", "value", "", "", "at by", "product how-many", "at", ""]);
        assert_eq!(read[1].line, 3);
        // Of a file whose brackets are not closed, what can be read is.
        assert_eq!(names(Language::Clojure, "(defrecord Payment [at])\n(defn broken [\n")[0], "record Payment");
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
            ("src/gallery/run/core.clj", Some("core")),
            ("src/gallery/run_log.cljs", Some("run_log")),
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
            ("src/gallery/run_test.clj", true),
            ("src/gallery/run_test.cljc", true),
            ("test/gallery/fixtures.clj", true),
            ("tests/gallery/fixtures.clj", true),
            ("src/gallery/latest.clj", false),
            ("test/gallery/run.py", false),
            ("test/run.rs", false),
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
            (Language::Clojure, "(defn f [])\n", "(defrecord A [b])\n(defn f [c])\n", "A"),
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
