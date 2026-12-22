//! The walls written for import-linter, which a project in Python may run on its server. They repeat the rule
//! of `may_import` as far as that tool can see: `docs/reference/walls.md` says how far that is.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::{Walls, python, slashed};

/// A tool for which the walls are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    /// For Rust. Nothing is written for it any more: a file that four-loops wrote is left over.
    AstGrep,
    /// For Python.
    ImportLinter,
}

/// How a file of configuration differs from the one that the walls give.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutOfStep {
    /// It is what the walls give, but for these concepts' folders, which it lacks or has too many.
    Folders(Vec<PathBuf>),
    /// It differs in something else.
    Otherwise,
}

/// The line of a file's head that says who wrote it.
const WRITTEN: &str = "# Written by `four-loops page`: an edit here is lost.";

/// How the line begins that names the concepts' folders from which a file was written.
const FOLDERS: &str = "# Concepts' folders: ";

impl Tool {
    pub const ALL: [Tool; 2] = [Tool::AstGrep, Tool::ImportLinter];

    /// The file of its configuration, from the project's root.
    pub fn file(self) -> &'static str {
        match self {
            Tool::AstGrep => ".four-loops/walls/ast-grep.yml",
            Tool::ImportLinter => ".four-loops/walls/import-linter.ini",
        }
    }
}

impl Walls {
    /// The contracts of import-linter, two for each walled folder that is a package: one forbids the other
    /// packages, one the package that holds them all. None without a concept, nor where nothing is to be forbidden.
    pub fn configuration(&self, tool: Tool) -> Option<String> {
        if tool == Tool::AstGrep {
            return None;
        }
        // The packages among the folders, each with the folder from which its imports are found.
        let folders = self.concepts.iter().chain([&self.syncs, &self.shared]);
        let packages = folders.filter(|folder| self.sources.contains(&folder.join("__init__.py")));
        let packages: BTreeMap<&PathBuf, PathBuf> =
            packages.map(|folder| (folder, python::root(&self.sources, folder))).collect();
        let dotted =
            |root: &Path, folder: &Path| slashed(folder.strip_prefix(root).unwrap_or(folder)).replace('/', ".");
        let mut tops = BTreeSet::new();
        let mut contracts = String::new();
        for folder in self.concepts.iter().chain([&self.shared]) {
            let Some(root) = packages.get(folder) else { continue };
            let (name, module) = (self.name(&self.place(folder)), dotted(root, folder));
            tops.insert(module.split('.').next().unwrap_or(&module).to_owned());
            // import-linter refuses a contract between a package and one that it holds.
            let apart = |other: &&PathBuf| !other.starts_with(folder) && !folder.starts_with(other);
            let others = self.concepts.iter().chain([&self.syncs]).filter(apart);
            let others: Vec<String> =
                others.filter_map(|other| packages.get(other).map(|root| dotted(root, other))).collect();
            if !others.is_empty() {
                contracts.push_str(&format!(
                    "\n[importlinter:contract:{module}]\n\
                     name = {name} imports no other concept and no synchronization\n\
                     type = forbidden\nsource_modules =\n    {module}\nforbidden_modules =\n    {}\n\
                     allow_indirect_imports = True\n",
                    others.join("\n    ")
                ));
            }
            if let Some(top) = python::package(root, folder).map(|top| dotted(root, &top)) {
                contracts.push_str(&format!(
                    "\n[importlinter:contract:{module}-root]\n\
                     name = {name} does not go round the walls through {top}\n\
                     type = forbidden\nas_packages = False\nsource_modules =\n    {module}\n    {module}.**\n\
                     forbidden_modules =\n    {top}\nallow_indirect_imports = True\n"
                ));
            }
        }
        let roots: BTreeSet<String> = packages.values().map(|root| slashed(root)).collect();
        let roots: Vec<String> = roots.into_iter().filter(|root| !root.is_empty()).collect();
        let path = if roots.is_empty() { String::new() } else { format!("PYTHONPATH={} ", roots.join(":")) };
        let folders: Vec<String> = self.concepts.iter().map(|folder| slashed(folder)).collect();
        let tops: Vec<String> = tops.into_iter().collect();
        (!folders.is_empty() && !contracts.is_empty()).then(|| {
            format!(
                "# From the project's root: {path}lint-imports {}\n\
                 {WRITTEN}\n\
                 # `four-loops check` is the judge. This file does not see a folder without an `__init__.py`, nor a wall \
                 between a concept and one whose folder lies in its own.\n\
                 {FOLDERS}{}\n[importlinter]\nroot_packages =\n    {}\n{contracts}",
                tool.file(),
                folders.join(", "),
                tops.join("\n    ")
            )
        })
    }

    /// How the configuration of a tool, as it is written if it is, differs from what these walls give; nothing
    /// when they are in step. Where they give none, one that four-loops wrote is left over, and another is not
    /// its own.
    pub fn out_of_step(&self, tool: Tool, written: Option<&str>) -> Option<OutOfStep> {
        let written = written.unwrap_or_default().replace("\r\n", "\n");
        match self.configuration(tool) {
            Some(given) if given == written => return None,
            None if !written.lines().any(|line| line == WRITTEN) => return None,
            _ => {}
        }
        let folders = written.lines().find_map(|line| line.strip_prefix(FOLDERS)).unwrap_or_default();
        let concepts: BTreeSet<PathBuf> =
            folders.split(", ").filter(|folder| !folder.is_empty()).map(PathBuf::from).collect();
        let differing: Vec<PathBuf> = self.concepts.symmetric_difference(&concepts).cloned().collect();
        let given = Walls { concepts, ..self.clone() }.configuration(tool).unwrap_or_default();
        Some(if given == written { OutOfStep::Folders(differing) } else { OutOfStep::Otherwise })
    }
}
