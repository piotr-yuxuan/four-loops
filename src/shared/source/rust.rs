// SPDX-License-Identifier: EUPL-1.2
//! The names at the top level of a file of Rust.

use tree_sitter::Node;

use super::{Kind, Name};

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

/// Reads the names of the items of a file in Rust, or of a module written inside one, but those that a test
/// attribute marks. A module without a body is left to its file.
pub fn items(parent: Node, text: &str, names: &mut Vec<Name>) {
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
                    names.extend(named(*kind, item, text));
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
pub fn marks_test(attribute: &str) -> bool {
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

/// The name of an item, with its fields or its variants when it is a type.
fn named(kind: Kind, item: Node, text: &str) -> Option<Name> {
    let body = item.child_by_field_name("body").filter(|_| kind.is_type());
    let members = body.iter().flat_map(|body| body.named_children(&mut body.walk()).collect::<Vec<_>>());
    let members = members.filter(|member| ["field_declaration", "enum_variant"].contains(&member.kind()));
    let fields = members.filter_map(|member| member.child_by_field_name("name")).collect();
    Name::read(kind, item.child_by_field_name("name")?, fields, text)
}
