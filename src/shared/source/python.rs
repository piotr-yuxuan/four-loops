// SPDX-License-Identifier: EUPL-1.2
//! The names at the root of a file of Python.

use tree_sitter::Node;

use super::{Kind, Name};

/// The calls that make a type in Python, `JobId = NewType("JobId", str)`.
const TYPE_MAKERS: [&str; 5] = ["NewType", "TypedDict", "NamedTuple", "namedtuple", "Enum"];

/// Reads the names that a file in Python defines at its root, those under an `if` or a `try` there included.
pub fn definitions(parent: Node, text: &str, names: &mut Vec<Name>) {
    for node in parent.named_children(&mut parent.walk()) {
        match node.kind() {
            "class_definition" => names.extend(declared(Kind::Class, node, "name", text)),
            "function_definition" => names.extend(declared(Kind::Function, node, "name", text)),
            "type_alias_statement" => names.extend(declared(Kind::Type, node, "left", text)),
            "expression_statement" => {
                let assignment = node.named_child(0).filter(|assignment| makes_type(*assignment, text));
                names.extend(assignment.and_then(|assignment| declared(Kind::Type, assignment, "left", text)));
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

/// The name that a node declares in one of its fields, with the attributes that the body of a class assigns.
fn declared(kind: Kind, node: Node, field: &str, text: &str) -> Option<Name> {
    let mut name = node.child_by_field_name(field)?;
    // What follows `type` is a type itself, perhaps with parameters.
    while matches!(name.kind(), "type" | "generic_type") {
        name = name.named_child(0)?;
    }
    let body = node.child_by_field_name("body").filter(|_| kind.is_type());
    let members = body.iter().flat_map(|body| body.named_children(&mut body.walk()).collect::<Vec<_>>());
    let members = members.filter(|member| member.kind() == "expression_statement");
    let fields = members.filter_map(|member| member.named_child(0)?.child_by_field_name("left")).collect();
    Name::read(kind, name, fields, text)
}
