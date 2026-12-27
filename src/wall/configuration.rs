// SPDX-License-Identifier: EUPL-1.2
//! The walls written for import-linter, which a project in Python may run on its server. They repeat the rule
//! of `may_import` as far as that tool can see: `docs/reference/walls.md` says how far that is.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::{Walls, python, slashed};

/// The file of the walls' configuration, from the project's root.
pub const CONFIGURATION: &str = ".four-loops/walls/import-linter.ini";

impl Walls {
    /// The contracts of import-linter, two for each walled folder that is a package: one forbids the other
    /// packages, one the package that holds them all. None without a concept, nor where nothing is to be forbidden.
    pub fn configuration(&self) -> Option<String> {
        // The packages among the folders, each with the folder from which its imports are found.
        let folders = self.concepts.iter().chain([&self.syncs, &self.shared]);
        let packages = folders.filter(|folder| self.sources.contains(&folder.join("__init__.py")));
        let packages: BTreeMap<&PathBuf, PathBuf> =
            packages.map(|folder| (folder, python::root(&self.sources, folder))).collect();
        let dotted =
            |root: &Path, folder: &Path| slashed(folder.strip_prefix(root).unwrap_or(folder)).replace('/', ".");
        let mut contracts = String::new();
        for folder in self.concepts.iter().chain([&self.shared]) {
            let Some(root) = packages.get(folder) else { continue };
            let (name, module) = (self.name(&self.place(folder)), dotted(root, folder));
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
        // import-linter takes what a contract names below none of these for another library, and refuses it.
        let top = |(folder, root): (&&PathBuf, &PathBuf)| dotted(root, folder).split('.').next().map(str::to_owned);
        let tops: Vec<String> = packages.iter().filter_map(top).collect::<BTreeSet<_>>().into_iter().collect();
        (!self.concepts.is_empty() && !contracts.is_empty()).then(|| {
            format!(
                "# From the project's root: {path}lint-imports {CONFIGURATION}\n\
                 # Written by `four-loops page`: an edit here is lost.\n\
                 # `four-loops check` is the judge. This file does not see a folder without an `__init__.py`, nor a wall \
                 between a concept and one whose folder lies in its own.\n\
                 [importlinter]\nroot_packages =\n    {}\n{contracts}",
                tops.join("\n    ")
            )
        })
    }
}
