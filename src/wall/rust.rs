//! The imports of a file of Rust: the paths that begin with `crate`, `self` or `super`, in `use` trees, in
//! types and expressions, and among the tokens of macros.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use tree_sitter::Node;

use super::{Import, Target};
use crate::shared::source::Language;

/// The imports of a file that lead inside its crate. A file that is in no crate has none.
pub fn imports(sources: &BTreeSet<PathBuf>, file: &Path, text: &str) -> Vec<Import> {
    let Some(root) = root(sources, file) else { return Vec::new() };
    let mut reader = Reader { sources, root: &root, text, begun: BTreeSet::new(), imports: Vec::new() };
    reader.read(Language::Rust.tree(text).root_node(), &module(&root, file));
    reader.imports
}

/// The root file of the crate that a file is in: the `lib.rs` or the `main.rs` of the nearest folder above
/// it that holds one.
pub fn root(sources: &BTreeSet<PathBuf>, file: &Path) -> Option<PathBuf> {
    let roots = |folder: &Path| ["lib.rs", "main.rs"].map(|name| folder.join(name));
    file.ancestors().skip(1).flat_map(roots).find(|root| sources.contains(root))
}

/// The names of the module that a file or a folder of a crate is, from the crate's root. The root itself is
/// in no walled folder: where its own paths lead decides nothing.
pub fn module(root: &Path, file: &Path) -> Vec<String> {
    let below = file.strip_prefix(root.with_file_name("")).unwrap_or(file).with_extension("");
    let mut names: Vec<String> = below.iter().map(|name| name.to_string_lossy().into_owned()).collect();
    if names.last().is_some_and(|name| name == "mod") {
        names.pop();
    }
    names
}

struct Reader<'t> {
    sources: &'t BTreeSet<PathBuf>,
    root: &'t Path,
    text: &'t str,
    /// Where the paths read so far begin. What a path begins with is a path too, `crate::run` in
    /// `crate::run::Outcome`, and is not read again.
    begun: BTreeSet<usize>,
    imports: Vec<Import>,
}

impl Reader<'_> {
    /// Reads the imports of a node that stands in a module, given by its names from the crate's root.
    fn read(&mut self, node: Node, module: &[String]) {
        let inner: Vec<String>;
        let mut module = module;
        match node.kind() {
            // `pub(in crate::run)` says who sees an item, and imports nothing.
            "visibility_modifier" => return,
            "token_tree" | "token_repetition" => return self.tokens(node, module),
            "use_declaration" => {
                return node.child_by_field_name("argument").iter().for_each(|tree| self.tree(*tree, module, &[]));
            }
            // `extern crate self as root` names the crate's root, as `use crate as root` does.
            "extern_crate_declaration" => {
                let name = node.child_by_field_name("name").filter(|name| self.word(*name) == "self");
                return name.iter().for_each(|name| self.import(*name, module, vec!["crate".into()], false));
            }
            "mod_item" => {
                let name = node.child_by_field_name("name").map(|name| self.word(name));
                inner = module.iter().cloned().chain(name).collect();
                module = &inner;
            }
            "scoped_identifier" | "scoped_type_identifier" if self.begun.insert(node.start_byte()) => {
                self.import(node, module, self.names(node).unwrap_or_default(), false);
            }
            _ => {}
        }
        for child in node.named_children(&mut node.walk()) {
            self.read(child, module);
        }
    }

    /// Reads a tree of `use` whose braces stand after the names `before`: one import for each name that it
    /// brings in.
    fn tree(&mut self, tree: Node, module: &[String], before: &[String]) {
        let after = |path: Option<Node>| path.and_then(|path| self.names(path)).map(|names| [before, &names].concat());
        let path = tree.child_by_field_name("path");
        match tree.kind() {
            "use_list" => {
                for child in tree.named_children(&mut tree.walk()) {
                    self.tree(child, module, before);
                }
            }
            "scoped_use_list" => {
                if let (Some(names), Some(list)) = (after(path), tree.child_by_field_name("list")) {
                    self.tree(list, module, &names);
                }
            }
            "use_wildcard" => {
                let names = after(tree.named_child(0)).unwrap_or(before.to_vec());
                self.import(tree, module, names, true);
            }
            "use_as_clause" => self.import(tree, module, after(path).unwrap_or_default(), false),
            _ => self.import(tree, module, after(Some(tree)).unwrap_or_default(), false),
        }
    }

    /// Reads the paths among the tokens that a macro is given, or that it writes, which the grammar leaves as
    /// they come: each is read as the tree of a `use` of its own.
    fn tokens(&mut self, tree: Node, module: &[String]) {
        let tokens: Vec<Node> = tree.children(&mut tree.walk()).collect();
        let kind = |at: usize| tokens.get(at).map_or("", |token| token.kind());
        if tokens.get(1).is_some_and(|token| self.word(*token) == "in") {
            return; // As in `pub(in crate::run)`.
        }
        for (at, token) in tokens.iter().enumerate() {
            if ["token_tree", "token_repetition"].contains(&token.kind()) {
                // A module written among the tokens is one more step, as it is outside them.
                let inner = (at > 1 && kind(at - 2) == "mod").then(|| [module, &[self.word(tokens[at - 1])]].concat());
                self.tokens(*token, inner.as_deref().unwrap_or(module));
            }
            if !BEGINNINGS.contains(&self.word(*token).as_str()) || kind(at.wrapping_sub(1)) == "::" {
                continue;
            }
            let mut end = at;
            while kind(end + 1) == "::" && ["identifier", "super", "self", "*", "token_tree"].contains(&kind(end + 2)) {
                end += 2;
            }
            if end > at {
                let path = &self.text[token.end_byte()..tokens[end].end_byte()];
                let text = format!("use {}{path};", self.word(*token));
                let mut reader = Reader { text: &text, begun: BTreeSet::new(), imports: Vec::new(), ..*self };
                reader.read(Language::Rust.tree(&text).root_node(), module);
                let row = token.start_position().row;
                let found = reader.imports.into_iter().map(|found| Import { line: found.line + row, ..found });
                self.imports.extend(found);
            }
        }
    }

    /// Adds the import of these names, or of `all` that they hold, unless they lead to another crate or
    /// begin from a name that the file already has.
    fn import(&mut self, node: Node, module: &[String], mut names: Vec<String>, all: bool) {
        if !names.first().is_some_and(|first| BEGINNINGS.contains(&first.as_str())) {
            return;
        }
        let mut from_root = module.to_vec();
        for name in &names {
            match name.as_str() {
                "crate" => from_root.clear(),
                "super" => drop(from_root.pop()),
                "self" => {}
                _ => from_root.push(name.clone()),
            }
        }
        if names.len() > 1 && names.last().is_some_and(|last| last == "self") {
            names.pop(); // As in `use crate::run::{self}`.
        }
        names.extend(all.then(|| "*".to_owned()));
        let line = node.start_position().row + 1;
        self.imports.push(Import { line, path: names.join("::"), target: self.target(&from_root) });
    }

    /// The last file that these names lead to, from the crate's root; what the root holds when they lead to
    /// none.
    fn target(&self, names: &[String]) -> Target {
        let mut folder = self.root.with_file_name("");
        let mut target = Target::Root(self.root.to_owned());
        for name in names {
            let files = [folder.join(name).join("mod.rs"), folder.join(format!("{name}.rs"))];
            if let Some(file) = files.into_iter().find(|file| self.sources.contains(file)) {
                target = Target::Source(file);
            }
            folder.push(name);
        }
        target
    }

    /// The names of a path, or none when it begins otherwise than with a name, `<T as Of>::x` or `::std`.
    fn names(&self, path: Node) -> Option<Vec<String>> {
        match path.kind() {
            "scoped_identifier" | "scoped_type_identifier" => {
                let mut names = self.names(path.child_by_field_name("path")?)?;
                names.push(self.word(path.child_by_field_name("name")?));
                Some(names)
            }
            "generic_type" => self.names(path.child_by_field_name("type")?),
            "bracketed_type" | "line_comment" | "block_comment" => None,
            _ => Some(vec![self.word(path)]),
        }
    }

    /// The text of a word, without the marks of a raw one, `r#type`, or of a macro's own crate, `$crate`.
    fn word(&self, node: Node) -> String {
        let word = &self.text[node.byte_range()];
        if word == "$crate" { "crate".into() } else { word.trim_start_matches("r#").to_owned() }
    }
}

/// The words with which a path begins that leads inside the crate.
const BEGINNINGS: [&str; 3] = ["crate", "self", "super"];
