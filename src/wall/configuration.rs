//! The walls written for the tools that a project may run in its editor and in CI. Each file repeats the
//! rule of `may_import` as far as its tool can see: `docs/reference/walls.md` says how far that is.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::{Walls, python, rust, slashed};

/// A tool for which the walls are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    /// For Rust.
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
    /// The configuration of a tool, or none when it would hold no rule: no concept yet, or none whose code
    /// is in the tool's language.
    pub fn configuration(&self, tool: Tool) -> Option<String> {
        let (command, limits, rules) = match tool {
            Tool::AstGrep => (
                format!("ast-grep scan --rule {}", tool.file()),
                "what the crate's root holds, and a tree of `use` among the tokens of a macro; and by `super`, it \
                 takes for a concept a submodule of that name, or another item of that name in a `use`",
                self.ast_grep(),
            ),
            Tool::ImportLinter => {
                let roots: BTreeSet<String> = self.packages().map(|(_, root)| slashed(&root)).collect();
                let roots: Vec<String> = roots.into_iter().filter(|root| !root.is_empty()).collect();
                let path = if roots.is_empty() { String::new() } else { format!("PYTHONPATH={} ", roots.join(":")) };
                (
                    format!("{path}lint-imports {}", tool.file()),
                    "a folder without an `__init__.py`, nor a wall between a concept and one whose folder lies \
                     in its own",
                    self.import_linter(),
                )
            }
        };
        let folders: Vec<String> = self.concepts.iter().map(|folder| slashed(folder)).collect();
        (!folders.is_empty() && !rules.is_empty()).then(|| {
            format!(
                "# From the project's root, without an absolute path: {command}\n\
                 {WRITTEN}\n\
                 # `four-loops check` is the judge. This file does not see {limits}.\n\
                 {FOLDERS}{}\n{rules}",
                folders.join(", ")
            )
        })
    }

    /// How the configuration of a tool, as it is written if it is, differs from what these walls give; nothing
    /// when they are in step. Where they give none, one that four-loops wrote is left over, and another is not
    /// its own.
    pub fn out_of_step(&self, tool: Tool, written: Option<&str>) -> Option<OutOfStep> {
        let written = written.unwrap_or_default().replace("\r\n", "\n");
        if self.configuration(tool).is_none() && !written.lines().any(|line| line == WRITTEN) {
            return None;
        }
        let folders = written.lines().find_map(|line| line.strip_prefix(FOLDERS)).unwrap_or_default();
        let concepts: BTreeSet<PathBuf> =
            folders.split(", ").filter(|folder| !folder.is_empty()).map(PathBuf::from).collect();
        let differing: Vec<PathBuf> = self.concepts.symmetric_difference(&concepts).cloned().collect();
        let given = Walls { concepts, ..self.clone() }.configuration(tool).unwrap_or_default();
        match (given == written, differing.is_empty()) {
            (false, _) => Some(OutOfStep::Otherwise),
            (true, false) => Some(OutOfStep::Folders(differing)),
            (true, true) => None,
        }
    }

    /// The folders whose files the walls hold back, those of the concepts and the shared one, each with its
    /// name.
    fn walled(&self) -> impl Iterator<Item = (&Path, String)> {
        let folders = self.concepts.iter().chain([&self.shared]);
        folders.map(|folder| (folder.as_path(), self.name(&self.place(folder))))
    }

    /// The folders that a walled one may not import: those of the other concepts and of the synchronizations.
    fn forbidden(&self, from: &Path) -> impl Iterator<Item = &Path> {
        self.concepts.iter().chain([&self.syncs]).map(PathBuf::as_path).filter(move |folder| *folder != from)
    }

    /// One rule of ast-grep for each walled folder of a crate.
    fn ast_grep(&self) -> String {
        let mut rules = String::new();
        for (folder, name) in self.walled() {
            let Some(root) = rust::root(&self.sources, folder) else { continue };
            // The last names of the forbidden folders, by the names above them, those that hold this folder
            // apart: what lies in it is its own.
            let mut forbidden: BTreeMap<(bool, Vec<String>), Vec<String>> = BTreeMap::new();
            for other in self.forbidden(folder) {
                let mut names = rust::module(&root, other);
                let named = names.iter().flat_map(|name| name.chars()).all(|c| c.is_alphanumeric() || c == '_');
                let same_crate = rust::root(&self.sources, other).as_ref() == Some(&root);
                let moved = self.beside(&other.with_extension("rs")).is_none();
                if let Some(last) = names.pop().filter(|_| named && same_crate && moved) {
                    forbidden.entry((folder.starts_with(other), names)).or_default().push(last);
                }
            }
            if forbidden.is_empty() {
                continue;
            }
            let own = entering(&[vec![ROOT.to_owned()], rust::module(&root, folder)].concat());
            let mut crossing = Vec::new();
            for ((holds_this, above), last) in forbidden {
                let last = format!("({})", last.join("|"));
                let by_super = (!above.is_empty()).then(|| entering(&[SUPER.to_owned(), last.clone()]));
                let entering = entering(&[vec![ROOT.to_owned()], above, vec![last]].concat());
                crossing.push(if holds_this { json!({ "all": [entering, { "not": own }] }) } else { entering });
                crossing.extend(by_super);
            }
            let within = self.concepts.iter().chain([&self.syncs, &self.shared]);
            let within = within.filter(|other| *other != folder && other.starts_with(folder));
            let ignored: Vec<String> = within.map(|other| format!("{}/**", slashed(other))).collect();
            // One `super` in a `use` leaves a module that is written in the file, for the file's own names.
            let within_file = json!({
                "inside": {
                    "kind": "use_declaration",
                    "regex": r"\buse\s+(self::)?super::",
                    "not": { "regex": r"(?s)\bsuper\b.*\bsuper\b" },
                    "inside": { "kind": "mod_item", "stopBy": "end" },
                    "stopBy": "end",
                },
            });
            let rule = json!({ "any": crossing, "not": within_file });
            let message = format!(
                "This crosses the wall of {name}. A reaction between concepts belongs in {}/; a name or a value \
                 without meaning, in {}/. A value with a meaning stays where it is, and a synchronization hands it \
                 over. Do not copy the type.",
                slashed(&self.syncs),
                slashed(&self.shared)
            );
            rules.push_str(&format!(
                "---\nid: {}\nlanguage: Rust\nseverity: error\nmessage: {}\nfiles: {}\nignores: {}\nrule: {rule}\n",
                json!(format!("wall-{}", slashed(folder).replace('/', "-"))),
                json!(message),
                json!([format!("{}/**", slashed(folder))]),
                json!(ignored),
            ));
        }
        rules
    }

    /// The folders of concepts, the synchronizations' and the shared one that are packages of Python, each
    /// with the folder from which its imports are found.
    fn packages(&self) -> impl Iterator<Item = (&Path, PathBuf)> {
        let folders = self.concepts.iter().chain([&self.syncs, &self.shared]).map(PathBuf::as_path);
        let packages = folders.filter(|folder| self.sources.contains(&folder.join("__init__.py")));
        packages.map(|folder| (folder, python::root(&self.sources, folder)))
    }

    /// Two contracts of import-linter for each walled folder that is a package: one forbids the other
    /// packages, one the package that holds them all.
    fn import_linter(&self) -> String {
        let packages: BTreeMap<&Path, PathBuf> = self.packages().collect();
        let dotted =
            |root: &Path, folder: &Path| slashed(folder.strip_prefix(root).unwrap_or(folder)).replace('/', ".");
        let mut tops = BTreeSet::new();
        let mut contracts = String::new();
        for (folder, name) in self.walled() {
            let Some(root) = packages.get(folder) else { continue };
            let module = dotted(root, folder);
            tops.insert(module.split('.').next().unwrap_or(&module).to_owned());
            // import-linter refuses a contract between a package and one that it holds.
            let apart = |other: &&Path| !other.starts_with(folder) && !folder.starts_with(other);
            let others = self.forbidden(folder).filter(apart);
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
        if contracts.is_empty() {
            return contracts;
        }
        let tops: Vec<String> = tops.into_iter().collect();
        format!("[importlinter]\nroot_packages =\n    {}\n{contracts}", tops.join("\n    "))
    }
}

/// With what a path begins that leads inside the crate, as regular expressions: from the crate's root, or by
/// any number of `super`, which ast-grep cannot count.
const ROOT: &str = r"(\$?crate|(self::)?super(::super)*)";
const SUPER: &str = r"(self::)?super(::super)*";

/// The rule of ast-grep for the paths that begin with these names, each a regular expression: written whole,
/// spread over the braces of a `use`, or among the tokens of a macro. By `super`, a path that ends with them is
/// one only in a `use`: elsewhere it is that of an item, `super::run()`, which is no module.
fn entering(names: &[String]) -> Value {
    let begins = |from: usize| format!("^{}\\b", names[from..].join("::"));
    let alone = json!({
        "regex": format!("^{SUPER}::{}$", names[1..].join("::")),
        "not": { "inside": { "kind": "use_declaration", "stopBy": "end" } },
    });
    // What a longer path begins with is not a path of its own.
    let longer = ["scoped_identifier", "scoped_type_identifier", "scoped_use_list"].map(|kind| json!({ "kind": kind }));
    let whole = json!({
        "any": [{ "kind": "scoped_identifier" }, { "kind": "scoped_type_identifier" }],
        "regex": begins(0),
        "not": { "any": [
            { "inside": { "field": "path", "any": longer } },
            { "inside": { "kind": "visibility_modifier", "stopBy": "end" } },
            alone,
        ] },
    });
    // What stands in braces after the first names, by the number of these.
    let mut standing: Vec<Value> = Vec::new();
    for after in 1..names.len() {
        let before = (0..after).map(|from| {
            let path = json!({ "field": "path", "regex": format!("^{}$", names[from..after].join("::")) });
            let mut list = json!({ "kind": "scoped_use_list", "has": path });
            if from > 0 {
                list["inside"] = standing[from - 1]["inside"].clone();
            }
            list
        });
        standing.push(json!({ "inside": { "kind": "use_list", "inside": { "any": before.collect::<Vec<_>>() } } }));
    }
    let mut item = Vec::new();
    let mut list = vec![json!({ "has": { "field": "path", "regex": begins(0) } })];
    for (index, standing) in standing.iter().enumerate() {
        let inside = &standing["inside"];
        item.push(json!({ "inside": inside, "regex": begins(index + 1) }));
        list.push(json!({ "inside": inside, "has": { "field": "path", "regex": begins(index + 1) } }));
    }
    item.push(json!({ "inside": { "kind": "scoped_use_list", "any": list, "stopBy": "end" } }));
    let kinds = ["identifier", "self", "scoped_identifier", "use_as_clause", "use_wildcard"];
    let braced = json!({
        "all": [
            { "any": kinds.map(|kind| json!({ "kind": kind })) },
            { "inside": { "kind": "use_list" } },
            { "any": item },
        ],
    });
    // The tokens of the names after the first, and what the last of them precedes.
    let followed = |last: Option<Value>| {
        names[1..].iter().rev().fold(last, |after, name| {
            let mut word = json!({ "regex": format!("^{name}$") });
            if let Some(after) = after {
                word["precedes"] = after;
            }
            Some(json!({ "regex": "^::$", "precedes": word }))
        })
    };
    let goes_on = followed(Some(json!({ "regex": "^::$", "precedes": { "not": { "regex": "^<$" } } })));
    let in_use = json!({ "regex": "^use$", "stopBy": { "not": { "regex": "^(self|super|::)$" } } });
    let token = json!({
        "any": [
            { "kind": "crate" },
            { "kind": "metavariable", "regex": r"^\$crate$" },
            { "kind": "super", "any": [{ "follows": in_use }, { "precedes": goes_on }] },
        ],
        "inside": { "any": [{ "kind": "token_tree" }, { "kind": "token_repetition" }] },
        "precedes": followed(None),
    });
    json!({ "any": [whole, braced, token] })
}
