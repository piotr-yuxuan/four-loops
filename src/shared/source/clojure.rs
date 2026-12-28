// SPDX-License-Identifier: EUPL-1.2
//! The forms of a file of Clojure, and the names that it defines at its top level.

use tree_sitter::Node;

use super::{Kind, Name};

/// The forms that define a name that is read, whatever namespace they are written with, and what each defines.
const DEFINITIONS: [(&str, Kind); 9] = [
    ("defrecord", Kind::Record),
    ("deftype", Kind::Type),
    ("defprotocol", Kind::Protocol),
    ("defschema", Kind::Type),
    ("def", Kind::Type),
    ("defn", Kind::Function),
    ("defn-", Kind::Function),
    ("defmacro", Kind::Function),
    ("defmulti", Kind::Function),
];

/// The forms whose own definitions count as if they stood in their place.
const AROUND: [&str; 4] = ["do", "let", "when", "with-test"];

/// The forms at the top level of a file.
pub fn top(root: Node) -> Vec<Node> {
    unfolded(root.named_children(&mut root.walk()).collect())
}

/// The forms that a form holds.
pub fn held(form: Node) -> Vec<Node> {
    unfolded(form.children_by_field_name("value", &mut form.walk()).collect())
}

/// These forms, with those of each branch of a reader conditional in its place: `:id :uuid` for
/// `#?(:clj :id :cljs :uuid)`.
fn unfolded(forms: Vec<Node>) -> Vec<Node> {
    let mut unfolded_forms = Vec::new();
    for form in forms {
        let branches = || form.children_by_field_name("value", &mut form.walk()).skip(1).step_by(2).collect();
        match form.kind() {
            "read_cond_lit" => unfolded_forms.extend(unfolded(branches())),
            "splicing_read_cond_lit" => unfolded_forms.extend(unfolded(branches()).into_iter().flat_map(held)),
            _ => unfolded_forms.push(form),
        }
    }
    unfolded_forms
}

/// The `namespace` or the `name` of a symbol or of a keyword, empty where it has none.
pub fn part<'t>(node: Node, field: &str, text: &'t str) -> &'t str {
    node.child_by_field_name(field).map_or("", |part| &text[part.byte_range()])
}

/// Reads the names that these forms define, and those in a `do`, a `let`, a `when` or a `with-test` among them.
pub fn definitions(forms: Vec<Node>, text: &str, names: &mut Vec<Name>) {
    for form in forms.into_iter().filter(|form| form.kind() == "list_lit") {
        let within = held(form);
        let called = within.first().filter(|first| first.kind() == "sym_lit");
        let called = called.map_or("", |first| part(*first, "name", text));
        if AROUND.contains(&called) {
            definitions(within, text, names);
        } else if let Some((_, kind)) = DEFINITIONS.iter().find(|(definition, _)| *definition == called) {
            names.extend(defined(*kind, called, &within, text));
        }
    }
}

/// The name that a definition gives, with the fields of a record or of a type, or the keys of a schema. A `def` gives
/// one only when it is a type, by its case: `OrderLine`, and neither `LIMIT`, `limit` nor `Max-lines`.
fn defined(kind: Kind, called: &str, forms: &[Node], text: &str) -> Option<Name> {
    let name = forms.get(1).filter(|symbol| symbol.kind() == "sym_lit")?.child_by_field_name("name")?;
    let written = &text[name.byte_range()];
    let is_type = written.starts_with(char::is_uppercase)
        && written.contains(char::is_lowercase)
        && written.chars().all(char::is_alphanumeric);
    let fields = match called {
        "def" if !is_type => return None,
        "def" => forms[2..].iter().find_map(|form| keys(*form, text)).unwrap_or_default(),
        "defrecord" | "deftype" => forms.iter().find(|form| form.kind() == "vec_lit").map_or(vec![], |vector| {
            let given = held(*vector);
            // What follows `:-` is the type of the field before it.
            let is_field = |at: &usize| *at == 0 || &text[given[*at - 1].byte_range()] != ":-";
            let fields = (0..given.len()).filter(is_field).map(|at| given[at]);
            fields.filter(|field| field.kind() == "sym_lit").collect()
        }),
        _ => vec![],
    };
    Name::read(kind, name, fields.into_iter().filter_map(|field| field.child_by_field_name("name")).collect(), text)
}

/// The keys of the first `[:map ...]` in a form, itself or below it.
fn keys<'n>(form: Node<'n>, text: &str) -> Option<Vec<Node<'n>>> {
    let forms = held(form);
    let is_map = form.kind() == "vec_lit" && forms.first().is_some_and(|first| &text[first.byte_range()] == ":map");
    if is_map {
        let entries = forms.into_iter().filter(|entry| entry.kind() == "vec_lit");
        let keys = entries.filter_map(|entry| held(entry).first().copied());
        return Some(keys.filter(|key| key.kind() == "kwd_lit").collect());
    }
    let within = forms.into_iter().filter(|form| ["vec_lit", "list_lit"].contains(&form.kind()));
    within.filter_map(|form| keys(form, text)).next()
}
