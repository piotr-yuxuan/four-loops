//! The Rust adapter: the declarations of a source file, as tree-sitter parses it.
//!
//! The adapter is rules, not a parser: a table maps tree-sitter's node kinds to the kinds of
//! declaration that the vocabulary judges, and one walk of the tree reads their names. It
//! marks what only tests compile, and the members of trait implementations, whose names the
//! trait fixes. A file that does not parse yields what tree-sitter's error recovery kept.
//!
//! Beside items, it reads the names that the project chooses inside them: named fields,
//! variants, and the parameters and `let` bindings whose pattern is one identifier.

use std::rc::Rc;

use serde::{Deserialize, Serialize};
use tree_sitter::{InputEdit, Node, Parser, Point, Tree};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Kind {
    Struct,
    Enum,
    Union,
    Trait,
    Type,
    Function,
    Const,
    Static,
    Module,
    Macro,
    Field,
    Variant,
    Parameter,
    Local,
}

/// tree-sitter-rust's node kinds of the declarations the adapter reads, and the field that
/// holds each one's name.
const DECLARATIONS: [(&str, Kind, &str); 15] = [
    ("struct_item", Kind::Struct, "name"),
    ("enum_item", Kind::Enum, "name"),
    ("union_item", Kind::Union, "name"),
    ("trait_item", Kind::Trait, "name"),
    ("type_item", Kind::Type, "name"),
    ("function_item", Kind::Function, "name"),
    ("function_signature_item", Kind::Function, "name"),
    ("const_item", Kind::Const, "name"),
    ("static_item", Kind::Static, "name"),
    ("mod_item", Kind::Module, "name"),
    ("macro_definition", Kind::Macro, "name"),
    ("field_declaration", Kind::Field, "name"),
    ("enum_variant", Kind::Variant, "name"),
    ("parameter", Kind::Parameter, "pattern"),
    ("let_declaration", Kind::Local, "pattern"),
];

impl Kind {
    /// Whether the declaration is a type, which must belong to a concept's home.
    pub fn is_type(self) -> bool {
        matches!(self, Kind::Struct | Kind::Enum | Kind::Union | Kind::Trait | Kind::Type)
    }

    /// Whether the declaration is an item, rather than a name inside one.
    pub fn is_item(self) -> bool {
        !matches!(self, Kind::Field | Kind::Variant | Kind::Parameter | Kind::Local)
    }

    pub fn word(self) -> &'static str {
        match self {
            Kind::Struct => "struct",
            Kind::Enum => "enum",
            Kind::Union => "union",
            Kind::Trait => "trait",
            Kind::Type => "type alias",
            Kind::Function => "function",
            Kind::Const => "constant",
            Kind::Static => "static",
            Kind::Module => "module",
            Kind::Macro => "macro",
            Kind::Field => "field",
            Kind::Variant => "variant",
            Kind::Parameter => "parameter",
            Kind::Local => "local",
        }
    }
}

/// One declaration of a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Declaration {
    pub kind: Kind,
    pub name: String,
    /// The type of the `impl` or the trait that holds it, if any.
    pub scope: Option<String>,
    /// From 1.
    pub line: usize,
    /// Compiled only for tests: under `#[cfg(test)]`, `#![cfg(test)]` or a test attribute.
    pub test: bool,
    /// A member of `impl Trait for Type`, whose name the trait fixes.
    pub fixed: bool,
}

/// What a walk carries down the tree.
#[derive(Clone, Default)]
struct Within {
    /// Shared by every node below an `impl` or a trait, rather than copied into each.
    scope: Option<Rc<str>>,
    test: bool,
    fixed: bool,
}

fn parser() -> Parser {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).expect("the Rust grammar loads");
    parser
}

/// The declarations of a Rust source, in the order of the text.
pub fn declarations(source: &str) -> Vec<Declaration> {
    parser().parse(source, None).map_or_else(Vec::new, |tree| read(&tree, source))
}

/// The declarations of a source before and after an edit. The text after is parsed from the
/// tree before, told where the texts differ, between their common start and common end, so
/// that tree-sitter parses again only what the edit touched.
pub fn edited(before: &str, after: &str) -> (Vec<Declaration>, Vec<Declaration>) {
    let mut parser = parser();
    let Some(mut tree) = parser.parse(before, None) else { return (Vec::new(), declarations(after)) };
    let old = read(&tree, before);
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
    let new = parser.parse(after, Some(&tree)).map_or_else(Vec::new, |tree| read(&tree, after));
    (old, new)
}

fn read(tree: &Tree, source: &str) -> Vec<Declaration> {
    let mut found = Vec::new();
    walk(tree.root_node(), source, &Within::default(), &mut found);
    found
}

/// Walks the named children of a node: attributes mark the item after them, items are read,
/// and every child that may hold items is walked in turn for the items it nests.
fn walk(node: Node, source: &str, within: &Within, found: &mut Vec<Declaration>) {
    let text =
        |node: Node| node.utf8_text(source.as_bytes()).unwrap_or_default().split_whitespace().collect::<String>();
    let mut test = within.test;
    let mut marked = false;
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        let kind = child.kind();
        match kind {
            "attribute_item" => {
                marked |= test_attribute(&text(child));
                continue;
            }
            "inner_attribute_item" => {
                test |= text(child).starts_with("#![cfg(test");
                continue;
            }
            "line_comment" | "block_comment" => continue,
            _ => {}
        }
        let item_test = test || marked;
        marked = false;
        // The field is looked up only for a declaration: a lookup by name costs more than the
        // walk. A pattern that is not one identifier, such as a tuple's, names nothing here.
        let declared = DECLARATIONS.iter().find(|(declared, _, _)| *declared == kind);
        let named = declared.and_then(|(_, item, field)| Some((item, child.child_by_field_name(field)?)));
        if let Some((item, name)) = named.filter(|(_, name)| name.kind().ends_with("identifier")) {
            found.push(Declaration {
                kind: *item,
                name: text(name),
                scope: within.scope.as_deref().map(str::to_owned),
                line: name.start_position().row + 1,
                test: item_test,
                fixed: within.fixed,
            });
        }
        // Tokens, the arguments of macros and paths hold no item that tree-sitter reads.
        if child.child_count() == 0 || matches!(kind, "token_tree" | "use_declaration" | "string_literal") {
            continue;
        }
        let inner = match kind {
            "impl_item" => {
                let base =
                    child.child_by_field_name("type").map(|t| text(t).split('<').next().unwrap_or("").to_owned());
                let scope = base.map(|t| Rc::from(t.rsplit("::").next().unwrap_or(&t)));
                Within { scope, test: item_test, fixed: child.child_by_field_name("trait").is_some() }
            }
            "trait_item" => Within {
                scope: child.child_by_field_name("name").map(|n| Rc::from(text(n))),
                test: item_test,
                fixed: within.fixed,
            },
            // What the body of a trait implementation's member declares, its author names.
            "function_item" => Within { scope: within.scope.clone(), test: item_test, fixed: false },
            _ => Within { scope: within.scope.clone(), test: item_test, fixed: within.fixed },
        };
        walk(child, source, &inner, found);
    }
}

/// Whether an outer attribute makes its item test code: `#[cfg(test)]`, `#[test]`,
/// `#[tokio::test]`, `#[rstest]`, `#[test_case(...)]`, `#[cfg(all(test, ...))]`.
fn test_attribute(text: &str) -> bool {
    let inside = text.trim_start_matches("#[").trim_end_matches(']');
    inside.starts_with("cfg(test")
        || inside.starts_with("cfg(all(test")
        || inside == "test"
        || inside.ends_with("::test")
        || inside.starts_with("rstest")
        || inside.starts_with("test_case")
}

/// What `after` holds that `before` lacks, counted by a key, such as a declaration's kind,
/// scope and name, so that one moved within a file is not new and a second one of a key is.
pub fn added<'a, T, K: PartialEq>(before: &[T], after: &'a [T], key: impl Fn(&T) -> K) -> Vec<&'a T> {
    let mut remaining: Vec<K> = before.iter().map(&key).collect();
    after
        .iter()
        .filter(|item| {
            let found = remaining.iter().position(|k| *k == key(item));
            found.map(|at| remaining.swap_remove(at)).is_none()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = r#"
//! A module.
pub struct Relation<T: Clone> { name: T }
pub(crate) enum Kind { Copy, Derive }
type Alias = u8;
pub trait Reads { fn reads(&self); }
impl<T: Clone> Relation<T> {
    pub fn read(text: &str) -> Self { todo!() }
    fn local() { struct Inner; }
}
impl std::fmt::Display for Relation<u8> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { Ok(()) }
}
const LIMIT: usize = 3;
static NAME: &str = "x";
macro_rules! row { () => {} }
mod nested { pub fn deep() {} }
#[cfg(test)]
#[allow(dead_code)]
mod tests {
    struct Fixture;
    #[test]
    fn works() {}
}
#[test]
fn alone() {}
"#;

    fn names(found: &[Declaration]) -> Vec<String> {
        found.iter().map(|d| format!("{}:{}", d.kind.word(), d.name)).collect()
    }

    #[test]
    fn every_item_is_read_with_its_kind_and_line() {
        let found: Vec<Declaration> = declarations(SOURCE).into_iter().filter(|d| d.kind.is_item()).collect();
        let expected = [
            "struct:Relation",
            "enum:Kind",
            "type alias:Alias",
            "trait:Reads",
            "function:reads",
            "function:read",
            "function:local",
            "struct:Inner",
            "function:fmt",
            "constant:LIMIT",
            "static:NAME",
            "macro:row",
            "module:nested",
            "function:deep",
            "module:tests",
            "struct:Fixture",
            "function:works",
            "function:alone",
        ];
        assert_eq!(names(&found), expected);
        assert_eq!(found[0].line, 3);
    }

    #[test]
    fn fields_variants_parameters_and_locals_are_read() {
        let source = "struct Row { cell: u8 }\n\
            enum Shape { Dot, Box { width: u8 } }\n\
            impl Row {\n    fn grow(&mut self, by: u8, mut times: u8) {\n        \
            let total = by * times;\n        let mut seen = 0;\n        let (a, b) = (1, 2);\n        \
            let add = |step: u8, extra| step + extra;\n    }\n}\n";
        let found = declarations(source);
        let expected = [
            "struct:Row",
            "field:cell",
            "enum:Shape",
            "variant:Dot",
            "variant:Box",
            "field:width",
            "function:grow",
            "parameter:by",
            "parameter:times",
            "local:total",
            "local:seen",
            "local:add",
            // A closure's typed parameter is a parameter; its untyped one and a tuple's
            // bindings are no single identifier that the table names.
            "parameter:step",
        ];
        assert_eq!(names(&found), expected);
        let by = found.iter().find(|d| d.name == "by").unwrap();
        assert_eq!((by.scope.as_deref(), by.line), (Some("Row"), 4));
        let items: Vec<&str> = found.iter().filter(|d| d.kind.is_item()).map(|d| d.name.as_str()).collect();
        assert_eq!(items, ["Row", "Shape", "grow"]);
    }

    #[test]
    fn test_code_and_members_of_trait_implementations_are_marked() {
        let found = declarations(SOURCE);
        let get = |name: &str| found.iter().find(|d| d.name == name).unwrap();
        assert!(get("tests").test && get("Fixture").test && get("works").test && get("alone").test);
        assert!(!get("Relation").test && !get("deep").test);
        assert!(get("fmt").fixed && !get("reads").fixed);
        assert!(!get("read").fixed);
        assert_eq!(get("read").scope.as_deref(), Some("Relation"));
        assert_eq!(get("fmt").scope.as_deref(), Some("Relation"));
        // A member's name is the trait's; what its body declares is its author's.
        let found = declarations("impl Show for Row { fn show(&self) { struct Local; fn helper() {} } }\n");
        let get = |name: &str| found.iter().find(|d| d.name == name).unwrap();
        assert!(get("show").fixed);
        assert!(!get("Local").fixed && !get("helper").fixed);
    }

    #[test]
    fn a_file_that_does_not_parse_keeps_what_it_can() {
        let found = declarations("struct Before;\nfn broken( { let x = ; }\nstruct After;\n");
        assert!(names(&found).contains(&"struct:Before".to_owned()));
        assert!(names(&found).contains(&"struct:After".to_owned()));
    }

    #[test]
    fn an_edit_reads_as_two_fresh_parses() {
        let edits = [
            ("struct A;\n", "struct Z;\nstruct A;\n"),
            (SOURCE, &SOURCE.replace("impl<T: Clone> Relation<T> {", "impl<T: Clone> Row<T> {")),
            (SOURCE, &SOURCE.replace("const LIMIT", "#[cfg(test)]\nconst LIMIT")),
            (SOURCE, &SOURCE.replace("mod nested { pub fn deep() {} }", "")),
            ("// é\nstruct A;\n", "// è\nstruct B;\n"),
            ("struct Ré;\n", "struct Rè;\nfn f() {}\n"),
            ("fn f() {}\n", ""),
            ("", "fn f() {}\n"),
        ];
        for (before, after) in edits {
            assert_eq!(edited(before, after), (declarations(before), declarations(after)), "{after}");
        }
    }

    #[test]
    fn added_declarations_are_counted_not_merely_named() {
        let before = declarations("struct A;\nfn f() {}\n");
        let after = declarations("fn f() {}\nstruct A;\nstruct B;\nmod m { struct A; }\n");
        let key = |d: &Declaration| (d.kind, d.scope.clone(), d.name.clone());
        let added: Vec<String> = added(&before, &after, key).iter().map(|d| d.name.clone()).collect();
        assert_eq!(added, ["B", "m", "A"]);
    }
}
