// SPDX-License-Identifier: EUPL-1.2
//! The imports of a file of Clojure: every name of the file that leads to a namespace of the project, or to a class,
//! wherever it stands.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use tree_sitter::Node;

use super::{Import, Target};
use crate::shared::source::Language;
use crate::shared::source::clojure::{held, part, top};

/// What the files of a project say of where a name leads.
#[derive(Debug, Clone, Default)]
pub struct Namespaces {
    /// The files that declare each namespace, whose `-` is written `_` as in a path.
    declared: BTreeMap<String, BTreeSet<PathBuf>>,
    /// The sources in Java. Each declares the class with which its path ends.
    java: BTreeSet<PathBuf>,
}

impl Namespaces {
    /// Those of a project with these files, whose texts are still to be read.
    pub fn among<'a>(files: impl IntoIterator<Item = &'a PathBuf>) -> Namespaces {
        let java = files.into_iter().filter(|file| file.extension().is_some_and(|extension| extension == "java"));
        Namespaces { java: java.cloned().collect(), ..Namespaces::default() }
    }

    /// Adds what the text of a file declares, by each `ns` at its top level.
    pub fn read(&mut self, file: &Path, text: &str) {
        let tree = Language::Clojure.tree(text);
        for form in top(tree.root_node()) {
            let forms = held(form);
            if called(&forms, text) == "ns" {
                let name = forms.get(1).map_or("", |name| part(*name, "name", text));
                self.declared.entry(name.replace('-', "_")).or_default().insert(file.to_owned());
            }
        }
    }
}

/// The imports of a file that lead inside the project.
pub fn imports(namespaces: &Namespaces, file: &Path, text: &str) -> Vec<Import> {
    let tree = Language::Clojure.tree(text);
    let top = top(tree.root_node());
    let mut reader = Reader { namespaces, file, text, top: &top, imports: Vec::new() };
    top.iter().for_each(|form| reader.read(*form));
    reader.imports
}

/// The clauses of `ns`, and the functions, that bring in a namespace.
const REQUIRES: [&str; 4] = ["require", "use", "require-macros", "use-macros"];

/// What a list calls, when that is a name of Clojure's own.
fn called<'t>(forms: &[Node], text: &'t str) -> &'t str {
    let own = |first: &&Node| ["", "clojure.core"].contains(&part(**first, "namespace", text));
    let first = forms.first().filter(|first| first.kind() == "sym_lit").filter(own);
    first.map_or("", |first| part(*first, "name", text))
}

struct Reader<'t> {
    namespaces: &'t Namespaces,
    file: &'t Path,
    text: &'t str,
    top: &'t [Node<'t>],
    imports: Vec<Import>,
}

impl Reader<'_> {
    fn read(&mut self, node: Node) {
        match node.kind() {
            // `#_` throws away what follows it.
            "dis_expr" => {}
            "list_lit" => self.list(node),
            "sym_lit" => {
                self.symbol(node);
                self.children(node);
            }
            "kwd_lit" => self.keyword(node),
            _ => self.children(node),
        }
    }

    fn children(&mut self, node: Node) {
        node.named_children(&mut node.walk()).for_each(|child| self.read(child));
    }

    fn list(&mut self, node: Node) {
        let forms = held(node);
        // `(comment [this text] ...)` within another form is a method of that name. No parameter holds a dot, as the
        // package of `(import [groceries.order Payment])` does.
        let dotted = |form: &Node| name(*form, self.text).is_some_and(|name| name.contains('.'));
        let parameters = |form: &Node| form.kind() == "vec_lit" && !held(*form).iter().any(dotted);
        let is_method = || forms.get(1).is_some_and(parameters) && !self.top.contains(&node);
        match called(&forms, self.text) {
            "comment" | "import" if is_method() => self.children(node),
            "comment" => {}
            "ns" => {
                // Its own name is no import, but what stands in the metadata of that name may be.
                forms.get(1).iter().for_each(|name| self.children(**name));
                forms.iter().skip(2).for_each(|clause| self.clause(*clause));
            }
            "import" => forms[1..].iter().for_each(|class| self.class(unquoted(*class))),
            word if REQUIRES.contains(&word) => {
                for form in &forms[1..] {
                    // Without a quote, it is a name of the program that holds what to require.
                    if form.kind() == "quoting_lit" { self.library(unquoted(*form), "") } else { self.read(*form) }
                }
            }
            _ => self.children(node),
        }
    }

    /// A clause of `ns`, `(:require ...)`.
    fn clause(&mut self, clause: Node) {
        let forms = held(clause);
        match forms.first().map_or("", |word| part(*word, "name", self.text)) {
            "import" => forms[1..].iter().for_each(|class| self.class(*class)),
            word if REQUIRES.contains(&word) => forms[1..].iter().for_each(|library| self.library(*library, "")),
            _ => self.read(clause),
        }
    }

    /// What `require` takes: a namespace, a vector that begins with one, or a prefix and the names after it.
    fn library(&mut self, library: Node, prefix: &str) {
        if let Some(name) = name(library, self.text) {
            let path = format!("{prefix}{name}");
            self.import(library, self.namespace(&path), path);
            return self.children(library);
        }
        let forms = held(library);
        let first = forms.first().copied().filter(|first| name(*first, self.text).is_some());
        let alone = library.kind() == "vec_lit" && forms.get(1).is_none_or(|second| second.kind() == "kwd_lit");
        match (library.kind(), first) {
            ("vec_lit" | "list_lit", Some(first)) if alone || !prefix.is_empty() => self.library(first, prefix),
            ("vec_lit" | "list_lit", Some(first)) => {
                let prefix = format!("{}.", part(first, "name", self.text));
                let names = forms[1..].iter().filter(|name| name.kind() != "kwd_lit");
                names.for_each(|name| self.library(*name, &prefix));
            }
            _ => self.read(library),
        }
    }

    /// What `import` takes: a class, or a package and the classes after it. Anything else is given to a function or to a
    /// method of that name, and is read as any code.
    fn class(&mut self, node: Node) {
        if let Some(path) = name(node, self.text) {
            return self.import(node, self.declaring(path), path.to_owned());
        }
        let forms = held(node);
        let names: Option<Vec<&str>> = forms.iter().map(|form| name(*form, self.text)).collect();
        match names.as_deref() {
            Some([package, classes @ ..]) if classes.iter().all(|class| !class.contains('.')) => {
                for (form, class) in forms[1..].iter().zip(classes) {
                    let path = format!("{package}.{class}");
                    self.import(*form, self.declaring(&path), path);
                }
            }
            _ => self.read(node),
        }
    }

    /// `groceries.order/pay`, `groceries.order`, `groceries.order.Payment.` or `groceries.order.Payment/create`.
    fn symbol(&mut self, node: Node) {
        let (namespace, name) = (part(node, "namespace", self.text), part(node, "name", self.text));
        let (path, shown) = match namespace {
            "" => (name.trim_end_matches('.'), name.to_owned()),
            _ => (namespace, format!("{namespace}/{name}")),
        };
        let is_class = path.rsplit('.').next().is_some_and(|last| last.starts_with(char::is_uppercase));
        if path.contains('.') {
            let found = self.namespace(path).or_else(|| self.declaring(path).filter(|_| is_class));
            self.import(node, found, shown);
        }
    }

    /// `:groceries.order/paid`, or what begins the map `#:groceries.order{:paid true}`. One that begins with `::` is
    /// written with an alias, which a `require` brings in.
    fn keyword(&mut self, node: Node) {
        let map = node.parent().filter(|map| map.child_by_field_name("prefix") == Some(node));
        let name = part(node, "name", self.text);
        let namespace = if map.is_some() { name } else { part(node, "namespace", self.text) };
        let written = &self.text[map.unwrap_or(node).byte_range()];
        if namespace.contains('.') && !written.trim_start_matches('#').starts_with("::") {
            let shown = if map.is_some() { format!("#:{namespace}") } else { format!(":{namespace}/{name}") };
            self.import(node, self.namespace(namespace), shown);
        }
    }

    /// The file that declares a namespace.
    fn namespace(&self, name: &str) -> Option<PathBuf> {
        self.nearest(self.namespaces.declared.get(&name.replace('-', "_"))?.iter())
    }

    /// The file that declares a class: the source in Java whose path ends with its name, else that of the namespace
    /// before its last name, where a record or a type is one. A class within another is where the other is.
    fn declaring(&self, class: &str) -> Option<PathBuf> {
        let class = class.split('$').next().unwrap_or_default().replace('-', "_");
        let (package, _) = class.rsplit_once('.')?;
        let java = PathBuf::from(format!("{}.java", class.replace('.', "/")));
        let java = self.namespaces.java.iter().filter(|file| file.ends_with(&java));
        self.nearest(java).or_else(|| self.namespace(package))
    }

    /// Of several files, the one that shares the most leading folders with the file read, then the first by its path.
    fn nearest<'f>(&self, files: impl Iterator<Item = &'f PathBuf>) -> Option<PathBuf> {
        let shared = |file: &&PathBuf| file.iter().zip(self.file).take_while(|(one, other)| one == other).count();
        files.min_by_key(|file| Reverse(shared(file))).cloned()
    }

    /// Adds the import of a name that leads to a file. One that leads to none is another library's.
    fn import(&mut self, node: Node, file: Option<PathBuf>, path: String) {
        let line = node.start_position().row + 1;
        self.imports.extend(file.map(|file| Import { line, path, target: Target::Source(file) }));
    }
}

/// The name of a symbol written without a slash, as a namespace, a package or a class is.
fn name<'t>(form: Node, text: &'t str) -> Option<&'t str> {
    let alone = form.kind() == "sym_lit" && part(form, "namespace", text).is_empty();
    alone.then(|| part(form, "name", text))
}

/// What a quote stands before, `[groceries.order :as order]` for `'[groceries.order :as order]`.
fn unquoted(form: Node) -> Node {
    held(form).first().copied().filter(|_| form.kind() == "quoting_lit").unwrap_or(form)
}
