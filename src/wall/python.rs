// SPDX-License-Identifier: EUPL-1.2
//! The imports of a file of Python: `import` and `from ... import`, relative ones and those for types alone
//! included.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use tree_sitter::Node;

use super::{Import, Target};
use crate::shared::source::Language;

/// The imports of a file that lead inside the project: an absolute one whose first name is found neither where
/// the file's packages lie nor at the project's root is another library's.
pub fn imports(sources: &BTreeSet<PathBuf>, file: &Path, text: &str) -> Vec<Import> {
    let mut reader = Reader { sources, root: root(sources, file), file, text, imports: Vec::new() };
    reader.read(Language::Python.tree(text).root_node());
    reader.imports
}

/// The folder from which the absolute imports of a file or a folder are found: the nearest `src/` above it
/// that is no package itself; else the folder above the topmost package of the chain that it is in; else the
/// project's root.
pub fn root(sources: &BTreeSet<PathBuf>, file: &Path) -> PathBuf {
    let package = |folder: &&Path| sources.contains(&folder.join("__init__.py"));
    let mut above = file.ancestors().skip(1);
    if let Some(src) = above.clone().find(|folder| folder.ends_with("src") && !package(folder)) {
        return src.to_owned();
    }
    let topmost = above.find(package).and_then(|nearest| nearest.ancestors().take_while(package).last());
    topmost.and_then(Path::parent).unwrap_or(Path::new("")).to_owned()
}

/// The topmost package that a file or a folder is in, below the root of its imports: its folder, and its
/// `__init__.py` when it has one.
pub fn package(root: &Path, file: &Path) -> Option<PathBuf> {
    file.strip_prefix(root).ok()?.parent()?.iter().next().map(|name| root.join(name))
}

struct Reader<'t> {
    sources: &'t BTreeSet<PathBuf>,
    root: PathBuf,
    file: &'t Path,
    text: &'t str,
    imports: Vec<Import>,
}

impl Reader<'_> {
    fn read(&mut self, node: Node) {
        match node.kind() {
            "import_statement" => {
                for name in node.children_by_field_name("name", &mut node.walk()) {
                    self.import(name, "", &self.text[self.dotted(name).byte_range()]);
                }
            }
            "import_from_statement" => {
                let Some(module) = node.child_by_field_name("module_name") else { return };
                let module = &self.text[module.byte_range()];
                for name in node.children_by_field_name("name", &mut node.walk()) {
                    self.import(name, module, &self.text[self.dotted(name).byte_range()]);
                }
                let all = node.named_children(&mut node.walk()).find(|child| child.kind() == "wildcard_import");
                if let Some(all) = all {
                    self.import(all, module, "*");
                }
            }
            _ => node.named_children(&mut node.walk()).for_each(|child| self.read(child)),
        }
    }

    /// The name that an item of an import brings in, whatever the file calls it.
    fn dotted<'n>(&self, item: Node<'n>) -> Node<'n> {
        if item.kind() == "aliased_import" { item.child_by_field_name("name").unwrap_or(item) } else { item }
    }

    /// Adds the import of a name from a module, unless it is another library's.
    fn import(&mut self, item: Node, module: &str, name: &str) {
        let absolute = module.trim_start_matches('.');
        let dots = module.len() - absolute.len();
        // What `import` names, or `from`, is a module, seen by git or not; the last name of `from ... import` may be none.
        let (modules, last) = if module.is_empty() { (name, "") } else { (absolute, name) };
        let first = modules.split('.').next().unwrap_or_default().trim();
        let below_root = self.source(&self.root.join(first)).is_some();
        let mut folder = if below_root { self.root.clone() } else { PathBuf::new() };
        let mut found = None;
        if dots > 0 {
            folder = self.file.ancestors().nth(dots).unwrap_or(Path::new("")).to_owned();
            found = Some(self.source(&folder).unwrap_or(folder.clone()));
        }
        for name in modules.split('.').map(str::trim).filter(|name| !name.is_empty()) {
            folder.push(name);
            found = self.source(&folder).or(found.map(|_| folder.clone()));
        }
        let Some(found) = self.source(&folder.join(last)).or(found) else { return };
        let top = package(&self.root, self.file);
        let roof = top.is_some_and(|top| found == top || found == top.join("__init__.py"));
        let target = if roof { Target::Root(found) } else { Target::Source(found) };
        let stop = if absolute.is_empty() || name.is_empty() { "" } else { "." };
        self.imports.push(Import {
            line: item.start_position().row + 1,
            path: format!("{module}{stop}{name}"),
            target,
        });
    }

    /// What Python loads for a module, given by its path without an ending: a package's `__init__.py`, a
    /// file, or a folder without an `__init__.py` that holds sources in Python, or in Rust, of which a module is
    /// compiled.
    fn source(&self, module: &Path) -> Option<PathBuf> {
        let files = [module.join("__init__.py"), module.with_extension("py")];
        let below = |folder: &Path| {
            let mut within = self.sources.range(folder.to_owned()..).take_while(|source| source.starts_with(folder));
            within.any(|source| match Language::of(source) {
                Some(Language::Rust | Language::Python) => true,
                Some(Language::Clojure) | None => false,
            })
        };
        files.into_iter().find(|file| self.sources.contains(file)).or(below(module).then(|| module.to_owned()))
    }
}
