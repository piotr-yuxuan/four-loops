//! What the walls find, on the forms of import and on the table of `docs/reference/walls.md`.

use std::process::Command;

use super::*;

/// The walls of a project with these sources, whose concepts are the folders `run`, `importing`, `photos` and
/// `photos/album` of `root`.
fn walls(root: &str, sources: &[(&str, &str)]) -> Walls {
    let concepts = ["run", "importing", "photos", "photos/album"].map(|name| Path::new(root).join(name));
    let sources = sources.iter().map(|(file, _)| PathBuf::from(file));
    Walls::declare(concepts, &format!("{root}/syncs"), &format!("{root}/shared"), sources)
}

fn verify(root: &str, sources: &[(&str, &str)]) -> Verified {
    walls(root, sources).verify(sources.iter().map(|(file, text)| (Path::new(*file), *text)))
}

/// The crossings of a file, each as `<line> <import>`, in a project whose other files import nothing.
fn crossings(root: &str, others: &[&str], file: &str, text: &str) -> Vec<String> {
    let mut sources: Vec<(&str, &str)> = others.iter().map(|other| (*other, "")).collect();
    sources.push((file, text));
    let verified = verify(root, &sources);
    let shown = verified.crossings.iter().map(|crossing| {
        assert_eq!(crossing.file, file);
        format!("{} {}", crossing.line, crossing.said.split('`').nth(1).unwrap())
    });
    shown.collect()
}

const RUST: [&str; 9] = [
    "src/main.rs",
    "src/run/mod.rs",
    "src/run/session.rs",
    "src/importing/mod.rs",
    "src/photos/mod.rs",
    "src/photos/album/mod.rs",
    "src/syncs/mod.rs",
    "src/shared/mod.rs",
    "src/parsing.rs",
];

/// The crossings of `src/importing/session.rs`, a file two modules below the crate's root.
fn rust(text: &str) -> Vec<String> {
    crossings("src", &RUST, "src/importing/session.rs", text)
}

const PYTHON: [&str; 9] = [
    "src/gallery/__init__.py",
    "src/gallery/run/__init__.py",
    "src/gallery/run/session.py",
    "src/gallery/importing/__init__.py",
    "src/gallery/photos/__init__.py",
    "src/gallery/photos/album/__init__.py",
    "src/gallery/syncs/__init__.py",
    "src/gallery/shared/__init__.py",
    "src/gallery/parsing.py",
];

/// The crossings of `src/gallery/importing/session.py`.
fn python(text: &str) -> Vec<String> {
    crossings("src/gallery", &PYTHON, "src/gallery/importing/session.py", text)
}

#[test]
fn a_use_tree_that_crosses_is_found() {
    assert_eq!(rust("use crate::run::Outcome;\n"), ["1 crate::run::Outcome"]);
    assert_eq!(rust("pub use crate::run::Outcome as Ending;\n"), ["1 crate::run::Outcome"]);
    assert_eq!(rust("\nuse crate::run::*;\n"), ["2 crate::run::*"]);
    assert_eq!(rust("use crate::run::r#final;\n"), ["1 crate::run::final"]);
    let tree = "use crate::{\n    parsing::parse,\n    run::{\n        self,\n        // a comment\n        session::{Session, start},\n    },\n    syncs,\n};\n";
    assert_eq!(
        rust(tree),
        ["4 crate::run", "6 crate::run::session::Session", "6 crate::run::session::start", "8 crate::syncs"]
    );
}

#[test]
fn a_path_in_a_type_or_an_expression_is_found() {
    let text = "struct Import {\n    run: Option<crate::run::Run<crate::photos::Photo>>,\n}\nfn end(import: &Import) {\n    \
                crate::run::finish::<u8>(&import.run);\n    <crate::run::Run as Clone>::clone(&import.run);\n    \
                crate::run::Of::<u8>::new();\n}\n";
    assert_eq!(
        rust(text),
        [
            "2 crate::run::Run",
            "2 crate::photos::Photo",
            "5 crate::run::finish",
            "6 crate::run::Run",
            "7 crate::run::Of::new"
        ]
    );
}

#[test]
fn a_path_by_super_is_found() {
    assert_eq!(rust("use super::super::run::Outcome;\n"), ["1 super::super::run::Outcome"]);
    assert_eq!(rust("use self::super::super::run;\n"), ["1 self::super::super::run"]);
    let inline = "mod tests {\n    use super::super::super::run;\n    use super::super::run;\n    use super::*;\n}\n";
    assert_eq!(rust(inline), ["2 super::super::super::run"], "a module in the file is one more step");
}

#[test]
fn a_path_in_a_macros_argument_is_found() {
    let text = "fn say() {\n    println!(\"{}\", crate::run::name());\n    assert!(matches!(run,\n        \
                crate::run::Outcome::Done { .. }));\n}\n";
    assert_eq!(rust(text), ["2 crate::run::name", "4 crate::run::Outcome::Done"]);
    assert_eq!(rust("m!(crate::run::of::<u8>(1));\n"), ["1 crate::run::of"]);
    let once = [("src/main.rs", ""), ("src/run/mod.rs", "m!(super::super::x, self.y, crate);\n")];
    assert_eq!(verify("src", &once).to_string(), "2 files and 1 import read, 1 file in no concept's folder");
    let written =
        "macro_rules! ended {\n    ($($run:expr),*) => {\n        $(\n$crate::run::finish($run));*\n    };\n}\n";
    assert_eq!(rust(written), ["4 crate::run::finish"]);
    let uses = "cfg_if! {\n    if #[cfg(unix)] {\n        use crate::{\n            run::{Outcome as Ending, *},\n        parsing};\n    }\n}\n";
    assert_eq!(rust(uses), ["4 crate::run::Outcome", "4 crate::run::*"]);
}

#[test]
fn a_module_written_in_a_macro_is_one_more_step() {
    // From a module of the file `src/importing/mod.rs`, one `super` leads to *importing*, two to the crate's root.
    let uses = "use super::*; use super::Session; use super::super::run;";
    for text in [
        format!("macro_rules! m {{\n    ($($name:ident),*) => {{ $(\n        mod $name {{ {uses} }}\n    )* }};\n}}\n"),
        format!("cfg_if! {{\n    if #[cfg(test)] {{\n        mod tests {{ {uses} }}\n    }}\n}}\n"),
        format!("macro_rules! m {{\n    () => {{\n        struct Here; mod inner {{ {uses} }}\n    }};\n}}\n"),
    ] {
        assert_eq!(crossings("src", &RUST, "src/importing/mod.rs", &text), ["3 super::super::run"], "{text}");
    }
}

#[test]
fn an_item_held_by_the_crates_root_crosses() {
    assert_eq!(rust("use crate::Outcome;\n"), ["1 crate::Outcome"]);
    assert_eq!(rust("fn f() { crate::in_parallel() }\n"), ["1 crate::in_parallel"]);
    assert_eq!(rust("use super::super::Outcome;\n"), ["1 super::super::Outcome"]);
}

#[test]
fn a_glob_or_an_alias_of_the_crates_root_crosses() {
    for (text, crossing) in [
        ("use crate::*;\n", "1 crate::*"),
        ("use crate as root;\n", "1 crate"),
        ("use super::super::*;\n", "1 super::super::*"),
        ("use crate::{self as root};\n", "1 crate"),
        ("extern crate self as root;\n", "1 crate"),
        ("\npub(crate) extern crate self as root;\n", "2 crate"),
    ] {
        assert_eq!(rust(text), [crossing], "{text}");
    }
    assert_eq!(rust("extern crate serde as root;\n"), [""; 0], "another crate");
}

#[test]
fn words_in_comments_and_strings_import_nothing() {
    let text = "//! `crate::run::Outcome`\n/* use crate::run; */\n/// [`crate::run`]\nfn f() -> &'static str {\n    \
                println!(\"crate::run::Outcome\"); // crate::run\n    r#\"use crate::run;\"#\n}\n";
    assert_eq!(rust(text), [""; 0]);
}

#[test]
fn who_sees_an_item_is_no_import() {
    let text = "pub(crate) struct A;\npub(in crate::run) struct B;\nm! { pub(crate) struct C; pub(in crate::run) struct D; }\n";
    assert_eq!(rust(text), [""; 0]);
}

#[test]
fn a_rust_path_is_followed_as_deep_as_its_files_go() {
    let others = ["src/lib.rs", "src/run.rs", "src/run/session.rs"];
    let text = "use crate::run::session::Session;\nuse crate::run::Outcome;\n";
    let found = crossings("src", &others, "src/importing/mod.rs", text);
    assert_eq!(found, ["1 crate::run::session::Session"], "src/run.rs is not in the folder yet");
}

#[test]
fn an_import_that_crosses_is_found() {
    let text = "import os, gallery.run.session as session\nif True:\n    import gallery.syncs\n";
    assert_eq!(python(text), ["1 gallery.run.session", "3 gallery.syncs"]);
}

#[test]
fn a_from_import_that_crosses_is_found() {
    let text = "from gallery.run import Outcome\nfrom gallery import (\n    parsing,\n    run as r,\n    syncs,\n)\n\
                from gallery.photos import *\n";
    assert_eq!(python(text), ["1 gallery.run.Outcome", "4 gallery.run", "5 gallery.syncs", "7 gallery.photos.*"]);
}

#[test]
fn a_relative_import_that_crosses_is_found() {
    let text = "from ..run import Outcome\nfrom .. import run\nfrom . import run\nfrom .run import x\n\
                from ..photos.album import Album\n";
    let crossing = ["1 ..run.Outcome", "2 ..run", "5 ..photos.album.Album"];
    assert_eq!(python(text), crossing);
    let from_init = crossings("src/gallery", &PYTHON, "src/gallery/importing/__init__.py", text);
    assert_eq!(from_init, crossing, "a package's own file counts its dots from the package");
}

#[test]
fn an_import_for_types_alone_counts() {
    let text = "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    from gallery.run import Outcome\n";
    assert_eq!(python(text), ["3 gallery.run.Outcome"]);
}

#[test]
fn a_name_held_by_the_packages_root_crosses() {
    assert_eq!(python("from gallery import Outcome\n"), ["1 gallery.Outcome"]);
    assert_eq!(python("from .. import Outcome\n"), ["1 ..Outcome"]);
}

#[test]
fn the_packages_root_itself_crosses() {
    let text = "import gallery\nimport gallery as g\nfrom gallery import *\nfrom .. import *\n";
    assert_eq!(python(text), ["1 gallery", "2 gallery", "3 gallery.*", "4 ..*"]);
}

#[test]
fn a_module_that_git_does_not_see_lies_where_its_path_says() {
    let elsewhere = "from gallery._version import version\nfrom .._version import version\nimport gallery._version\n\
                     from gallery.built.deep import x\n";
    assert_eq!(python(elsewhere), [""; 0]);
    let within = "from gallery.run._speedups import fast\nimport gallery.run._speedups\n";
    assert_eq!(python(within), ["1 gallery.run._speedups.fast", "2 gallery.run._speedups"]);
    // Nothing tells a module that git does not see from a name that the package holds.
    assert_eq!(python("from gallery import _version\n"), ["1 gallery._version"]);
}

#[test]
fn a_package_without_an_init_file_is_read() {
    let others = ["src/acme/run/__init__.py"];
    let found = crossings("src/acme", &others, "src/acme/importing/__init__.py", "from acme.run import Outcome\n");
    assert_eq!(found, ["1 acme.run.Outcome"]);
    let others = ["src/acme/run/session.py"];
    let text = "from acme.run import session\nfrom acme import run\n";
    let found = crossings("src/acme", &others, "src/acme/importing/session.py", text);
    assert_eq!(found, ["1 acme.run.session", "2 acme.run"], "nor in the concept's folder");
}

#[test]
fn packages_are_found_where_no_src_holds_them() {
    let others = ["backend/gallery/__init__.py", "backend/gallery/run/__init__.py"];
    let text = "from gallery.run import Outcome\n";
    for file in ["backend/gallery/importing/__init__.py", "backend/gallery/importing/deep/session.py"] {
        assert_eq!(crossings("backend/gallery", &others, file, text), ["1 gallery.run.Outcome"], "{file}");
    }
    let found = crossings("gallery", &["gallery/run/x.py"], "gallery/importing/y.py", text);
    assert_eq!(found, ["1 gallery.run.Outcome"], "without any __init__.py, from the project's root");
}

/// As in a program that is run by `python -m src.main`.
#[test]
fn an_import_from_the_projects_root_is_found() {
    let text = "from src.gallery.run import Outcome\nimport src.gallery.run.session\nfrom src.gallery import Outcome\n\
                from src.gallery.parsing import parse\nfrom source.run import x\n";
    let expected = ["1 src.gallery.run.Outcome", "2 src.gallery.run.session", "3 src.gallery.Outcome"];
    assert_eq!(python(text), expected);
    // The nearest `src/` comes first.
    let others = ["src/gallery/run/__init__.py", "gallery/run.py"];
    let found = crossings("src/gallery", &others, "src/gallery/importing/a.py", "from gallery.run import Outcome\n");
    assert_eq!(found, ["1 gallery.run.Outcome"]);
}

#[test]
fn words_in_the_text_of_python_import_nothing() {
    let text = "\"\"\"\nfrom gallery.run import Outcome\n\"\"\"\n# import gallery.run\nx = 'import gallery.run'\n";
    assert_eq!(python(text), [""; 0]);
}

/// An import of each folder from each folder: the table, whose rows are where the file lies.
#[test]
fn what_the_table_allows_is_silent() {
    let imports = [
        ("run", "crate::run::x"),
        ("importing", "crate::importing::x"),
        ("photos", "crate::photos::x"),
        ("album", "crate::photos::album::x"),
        ("syncs", "crate::syncs::x"),
        ("shared", "crate::shared::x"),
        ("elsewhere", "crate::parsing::x"),
        ("root", "crate::x"),
    ];
    for (file, allowed) in [
        ("src/run/deep/file.rs", vec!["run", "shared", "elsewhere"]),
        ("src/photos/file.rs", vec!["photos", "shared", "elsewhere"]),
        ("src/photos/album/file.rs", vec!["album", "shared", "elsewhere"]),
        ("src/shared/file.rs", vec!["shared", "elsewhere"]),
        ("src/syncs/file.rs", imports.map(|(name, _)| name).to_vec()),
        ("src/file.rs", imports.map(|(name, _)| name).to_vec()),
        ("src/main.rs", imports.map(|(name, _)| name).to_vec()),
    ] {
        for (name, import) in imports {
            let found = crossings("src", &RUST, file, &format!("use {import};\n"));
            assert_eq!(found.is_empty(), allowed.contains(&name), "{import} in {file}");
        }
    }
    let python =
        python("import os\nimport numpy as np\nfrom gallery.shared import paths\nfrom gallery import parsing\n");
    assert_eq!(python, [""; 0]);
}

#[test]
fn a_crossing_says_where_and_where_the_thing_belongs() {
    let said = |file: &str, import: &str| {
        let mut sources: Vec<(&str, &str)> = RUST.iter().map(|other| (*other, "")).collect();
        let text = format!("\nuse {import};\n");
        sources.push((file, &text));
        verify("src", &sources).crossings[0].to_string()
    };
    assert_eq!(
        said("src/importing/session.rs", "crate::run::Outcome"),
        "src/importing/session.rs:2: `crate::run::Outcome` crosses the wall between importing and run. If this is a \
         reaction of one to the other, it belongs in src/syncs/; if it is a name or a value without meaning, in \
         src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the \
         type."
    );
    assert_eq!(
        said("src/shared/day.rs", "crate::run::Outcome"),
        "src/shared/day.rs:2: `crate::run::Outcome` crosses the wall between the shared folder and run. The shared \
         folder knows no concept: what needs the meaning of run belongs in src/run/, or in src/syncs/ if it is a \
         reaction. Do not copy the type."
    );
    assert_eq!(
        said("src/run/session.rs", "crate::syncs::hook"),
        "src/run/session.rs:2: `crate::syncs::hook` crosses the wall between run and the synchronizations. What takes \
         part in a reaction belongs in src/syncs/, which hands run what it needs. Do not copy the type."
    );
    assert_eq!(
        said("src/run/session.rs", "crate::Outcome"),
        "src/run/session.rs:2: `crate::Outcome` goes round the walls, through the root, src/main.rs. What the root \
         holds belongs to the concept whose meaning it has; if it is a name or a value without meaning, in \
         src/shared/; if it is a reaction, in src/syncs/. Do not copy the type."
    );
}

#[test]
fn code_beside_its_folder_gives_a_note_and_no_crossing() {
    let run = "use crate::importing::a;\nuse crate::photos::b;\nuse crate::shared::c;\nuse crate::parsing::d;\nuse crate::E;\n";
    let sources = [("src/main.rs", ""), ("src/run.rs", run), ("src/importing.rs", ""), ("src/photos/mod.rs", "")];
    let sources = [&sources[..], &[("src/shared/mod.rs", ""), ("src/parsing.rs", "")]].concat();
    let verified = verify("src", &sources);
    assert_eq!(verified.crossings, []);
    assert_eq!(
        verified.notes,
        [
            "src/run.rs: the code of run is not in its folder yet: 3 of its imports will cross a wall once it is \
             src/run/mod.rs",
            "src/importing.rs: the code of importing is not in its folder yet: 0 of its imports will cross a wall once \
             it is src/importing/mod.rs",
        ]
    );
}

#[test]
fn the_synchronizations_and_the_shared_values_beside_their_folders_give_a_note_too() {
    let sources =
        [("src/lib.rs", ""), ("src/syncs.rs", "use crate::run::x;\n"), ("src/shared.rs", "use crate::run::x;\n")];
    let verified = verify("src", &[&sources[..], &[("src/run/mod.rs", "use crate::syncs::y;\n")]].concat());
    assert_eq!(verified.crossings, []);
    assert_eq!(
        verified.notes,
        [
            "src/syncs.rs: the code of the synchronizations is not in its folder yet: 0 of its imports will cross a \
             wall once it is src/syncs/mod.rs",
            "src/shared.rs: the code of the shared folder is not in its folder yet: 1 of its imports will cross a wall \
             once it is src/shared/mod.rs",
        ]
    );
}

#[test]
fn python_code_beside_its_folder_gives_a_note_until_its_folder_is_a_package() {
    let run = ("src/gallery/run.py", "from gallery.importing import a\n");
    let importing = ("src/gallery/importing/__init__.py", "from gallery.run import Outcome\n");
    let verified = verify("src/gallery", &[run, importing]);
    assert_eq!(verified.crossings, []);
    assert_eq!(
        verified.notes,
        [
            "src/gallery/run.py: the code of run is not in its folder yet: 1 of its imports will cross a wall once it is \
          src/gallery/run/__init__.py"
        ]
    );
    let verified = verify("src/gallery", &[run, importing, ("src/gallery/run/__init__.py", "")]);
    assert_eq!((verified.crossings.len(), verified.notes.len()), (1, 0));
}

#[test]
fn the_counts_leave_other_libraries_out() {
    let sources = [
        ("src/main.rs", "mod run;\nuse std::fs;\n"),
        ("src/run/mod.rs", "use crate::shared::path;\nuse serde::Serialize;\nuse self::session::Session;\n"),
        ("src/run/session.rs", ""),
        ("src/shared/mod.rs", ""),
        ("src/run/CONCEPT.md", "use crate::importing;\n"),
    ];
    assert_eq!(verify("src", &sources).to_string(), "4 files and 2 imports read, 1 file in no concept's folder");
    assert_eq!(verify("src", &sources[..1]).to_string(), "1 file and 0 imports read, 1 file in no concept's folder");
}

/// Writes a project of these sources in a scratch folder, with the configuration of a tool.
fn written(root: &str, sources: &[(&str, &str)], tool: Tool) -> tempfile::TempDir {
    let project = tempfile::tempdir().unwrap();
    let configuration = walls(root, sources).configuration(tool).unwrap();
    for (file, text) in sources.iter().chain([&(tool.file(), configuration.as_str())]) {
        let file = project.path().join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    project
}

/// ast-grep, run as the head of its file says, against `verify`, on every kind of crossing but those that
/// the head leaves to `check`.
#[test]
fn ast_grep_finds_the_same_crossings() {
    let importing = r#"
use crate::run::Outcome;
use crate::run_all::x;
use crate::{
    parsing::parse,
    run::Run,
    photos::{self, album::{Album, *}},
    photos::Photo as Picture,
    shared::path,
    syncs,
};
use crate::run::{
    session::{
        Session,
        start as begin,
    },
    // run
    *,
};
use {crate::run, std::fs};
use super::{super::run::Outcome as Ending, own};
use std::run::x;
pub(in crate::importing) struct Import(crate::run::Of<crate::photos::Photo>);
fn f() -> &'static str {
    // crate::run::finish()
    crate::run::finish::<crate::importing::Import>();
    crate::photos::album::open(crate::parsing::run::x);
    assert!(crate::run::done(super::super::photos::album::x, crate::parsing::x, crate::importing::x), "crate::run::x");
    super::super::run::finish();
    super::run(super::run::<u8>());
    assert!(super::run(super::run::<u8>()));
    assert!(super::super::run::done());
    "crate::run::finish()"
}
cfg_if! {
    if #[cfg(unix)] {
        use super::super::run;
        use super::own;
    }
}
macro_rules! m {
    ($x:expr) => {
        $(
            $crate::run::finish($x)
        )*
    };
}
mod tests {
    use super::super::super::run;
    use super::*;
    use super::{super::super::photos, run as own};
}
"#;
    // What a file calls its own may bear the name of a concept.
    let own = r#"
pub fn run() {}
pub struct Import;
mod session;
#[cfg(test)]
mod tests {
    use super::run;
    use super::{Import, run as photos};
    use super::{super::run, Import as One};
    use super::super::run as other;
    #[test]
    fn it_runs() {
        super::run();
        assert_eq!(super::run(), run());
    }
}
"#;
    let album = "use crate::photos::Photo;\nuse crate::photos::album::page;\nuse crate::{photos::{album::x,\n y}, \
                 run};\nuse crate::photos::{\n    album::{a, b},\n    c,\n};\n";
    let shop = "use crate::photos::Photo;\nuse crate::photos::album::Album;\nuse crate::run;\nuse super::album::x;\n\
                use crate::{photos::{\nalbum::y}};\nuse other::{photos::{\nalbum::z}};\n";
    let shared = "use crate::run;\nuse crate::shared::path;\nuse crate::photos::album;\n";
    let deeper = importing.replace("super::super", "super::super::super").replace("super::{", "super::super::{");
    let mut sources: Vec<(&str, &str)> = RUST.iter().map(|other| (*other, "")).collect();
    sources.extend([
        ("src/importing/deep/session.rs", deeper.as_str()),
        ("src/importing/session.rs", importing),
        ("src/importing/mod.rs", own),
        ("src/photos/album/page.rs", album),
        ("src/photos/shop.rs", shop),
        ("src/shared/path.rs", shared),
        ("src/syncs/hook.rs", importing),
        ("src/cli.rs", importing),
    ]);
    let project = written("src", &sources, Tool::AstGrep);
    let output = Command::new("ast-grep")
        .args(["scan", "--json=stream", "--rule", Tool::AstGrep.file()])
        .current_dir(project.path())
        .output()
        .expect("ast-grep runs: `nix develop` provides it");
    let said = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1), "{said}{}", String::from_utf8_lossy(&output.stderr));
    let found: BTreeSet<(String, u64)> = said
        .lines()
        .map(|line| {
            let found: serde_json::Value = serde_json::from_str(line).unwrap();
            let line = found["range"]["start"]["line"].as_u64().unwrap() + 1;
            (found["file"].as_str().unwrap().to_owned(), line)
        })
        .collect();
    let crossings = verify("src", &sources).crossings;
    let held_by_the_root = |crossing: &&Crossing| crossing.said.contains("through the root");
    let expected: BTreeSet<(String, u64)> = crossings
        .iter()
        .filter(|crossing| !held_by_the_root(crossing))
        .map(|crossing| (crossing.file.clone(), crossing.line as u64))
        .collect();
    assert_eq!(found, expected);
    assert!(expected.len() > 30, "{expected:?}");
}

#[test]
fn ast_grep_forbids_nobody_a_concept_whose_code_is_beside_its_folder() {
    let sources = |run| {
        let import = "use crate::run::Outcome;\nuse crate::photos::Photo;\n";
        [("src/main.rs", ""), (run, ""), ("src/importing/mod.rs", import), ("src/photos/mod.rs", "")]
    };
    let rules = |run| walls("src", &sources(run)).configuration(Tool::AstGrep).unwrap();
    assert!(!rules("src/run.rs").contains("(importing|run|"), "{}", rules("src/run.rs"));
    assert!(rules("src/run/mod.rs").contains("|run|"), "{}", rules("src/run/mod.rs"));
}

#[test]
fn ast_grep_is_told_of_the_folders_that_can_be_modules() {
    let concepts = ["src/run", "src/photo_album", "src/photo-album", "other/src/prices"].map(PathBuf::from);
    let sources = ["src/main.rs", "other/src/lib.rs"].map(PathBuf::from);
    let rules = Walls::declare(concepts, "src/syncs", "src/shared", sources).configuration(Tool::AstGrep).unwrap();
    assert!(rules.contains("(photo_album|syncs)"), "the walls of run:\n{rules}");
}

/// The contracts whose forms were tried with import-linter 2.18: see the test below, which runs it.
#[test]
fn import_linter_is_given_two_contracts_for_each_package() {
    let sources = [
        ("src/gallery/__init__.py", ""),
        ("src/gallery/run/__init__.py", ""),
        ("src/gallery/importing/session.py", ""),
        ("src/gallery/photos/__init__.py", ""),
        ("src/gallery/photos/album/__init__.py", ""),
        ("src/gallery/syncs/__init__.py", ""),
    ];
    let text = walls("src/gallery", &sources).configuration(Tool::ImportLinter).unwrap();
    let contracts = text.split_once("\n[importlinter]\n").unwrap().1;
    let forbids = |module: &str, name: &str, others: &str| {
        format!(
            "\n[importlinter:contract:gallery.{module}]\nname = {name} imports no other concept and no synchronization\n\
             type = forbidden\nsource_modules =\n    gallery.{module}\nforbidden_modules =\n{others}\
             allow_indirect_imports = True\n\n[importlinter:contract:gallery.{module}-root]\n\
             name = {name} does not go round the walls through gallery\ntype = forbidden\nas_packages = False\n\
             source_modules =\n    gallery.{module}\n    gallery.{module}.**\nforbidden_modules =\n    gallery\n\
             allow_indirect_imports = True\n"
        )
    };
    let expected = [
        "root_packages =\n    gallery\n".to_owned(),
        forbids("photos", "photos", "    gallery.run\n    gallery.syncs\n"),
        forbids("photos.album", "album", "    gallery.run\n    gallery.syncs\n"),
        forbids("run", "run", "    gallery.photos\n    gallery.photos.album\n    gallery.syncs\n"),
    ];
    assert_eq!(contracts, expected.concat());
}

#[test]
fn packages_at_the_top_have_no_root_to_go_round_through() {
    let sources = ["src/run/__init__.py", "src/importing/__init__.py"].map(|file| (file, ""));
    let text = walls("src", &sources).configuration(Tool::ImportLinter).unwrap();
    assert!(text.contains("root_packages =\n    importing\n    run\n") && !text.contains("-root]"), "{text}");
    let alone = walls("src", &sources[..1]);
    assert_eq!(alone.configuration(Tool::ImportLinter), None, "nothing to forbid");
}

/// import-linter, run as the head of its file says, against `verify`: a contract is broken when a file of its
/// folder has a crossing of its kind. It downloads import-linter the first time.
#[test]
#[ignore = "import-linter comes through uvx, from the network"]
fn import_linter_breaks_the_same_contracts() {
    let sources = [
        ("src/gallery/__init__.py", "Outcome = 1\n"),
        ("src/gallery/run/__init__.py", ""),
        ("src/gallery/run/session.py", "from gallery import Outcome\nfrom gallery.shared import path\n"),
        ("src/gallery/importing/__init__.py", "from gallery.importing import session\n"),
        (
            "src/gallery/importing/session.py",
            "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    from ..run.session import Session\n",
        ),
        ("src/gallery/photos/__init__.py", "from gallery import parsing\n"),
        ("src/gallery/photos/album/__init__.py", ""),
        ("src/gallery/photos/album/page.py", "from ...syncs import react\n"),
        ("src/gallery/syncs/__init__.py", "from gallery.run import session\nimport gallery\nreact = 1\n"),
        ("src/gallery/shared/__init__.py", ""),
        ("src/gallery/shared/path.py", "from .. import importing\n"),
        ("src/gallery/parsing.py", "from gallery.run import session\n"),
    ];
    let broken: BTreeSet<String> = verify("src/gallery", &sources)
        .crossings
        .iter()
        .map(|crossing| {
            let folder = Path::new(&crossing.file).parent().unwrap().file_name().unwrap().to_string_lossy();
            let round = crossing.said.contains("through the root");
            // What a nested folder breaks, the folder that holds it breaks too.
            format!("{folder} {}", if round { "does not go round" } else { "imports no other" })
        })
        .collect();
    let project = written("src/gallery", &sources, Tool::ImportLinter);
    let output = Command::new("uvx")
        .args(["--from", "import-linter==2.18", "lint-imports", "--no-cache", Tool::ImportLinter.file()])
        .current_dir(project.path())
        .env("PYTHONPATH", "src")
        .output()
        .expect("uvx runs");
    let said = String::from_utf8(output.stdout).unwrap();
    let mut found: BTreeSet<String> = BTreeSet::new();
    for line in said.lines().filter(|line| line.ends_with(" BROKEN")) {
        let kind = ["does not go round", "imports no other"].into_iter().find(|kind| line.contains(kind)).unwrap();
        let folder = line.split_once(' ').unwrap().0.replace("the", "shared");
        found.insert(format!("{folder} {kind}"));
    }
    assert!(found.remove("photos imports no other"), "{said}{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(found, broken, "{said}");
    assert_eq!(broken.len(), 4, "{broken:?}");
}

#[test]
fn a_configuration_is_out_of_step_by_folders_or_otherwise() {
    let rust: Vec<(&str, &str)> = RUST.iter().map(|other| (*other, "")).collect();
    let python: Vec<(&str, &str)> = PYTHON.iter().map(|other| (*other, "")).collect();
    for (tool, root, sources) in [(Tool::AstGrep, "src", rust), (Tool::ImportLinter, "src/gallery", python)] {
        let all = walls(root, &sources);
        let album = Path::new(root).join("photos/album");
        let fewer = Walls {
            concepts: all.concepts.iter().filter(|folder| **folder != album).cloned().collect(),
            ..all.clone()
        };
        let (text, former) = (all.configuration(tool).unwrap(), fewer.configuration(tool).unwrap());
        assert_eq!(all.out_of_step(tool, Some(&text)), None);
        assert_eq!(all.out_of_step(tool, Some(&text.replace('\n', "\r\n"))), None);
        assert_eq!(all.out_of_step(tool, Some(&former)), Some(OutOfStep::Folders(vec![album.clone()])));
        assert_eq!(fewer.out_of_step(tool, Some(&text)), Some(OutOfStep::Folders(vec![album])));
        let missing = OutOfStep::Folders(all.concepts.iter().cloned().collect());
        assert_eq!(all.out_of_step(tool, None), Some(missing));
        for spoilt in [format!("{text}#\n"), former.replacen("run", "ran", 1), "by hand\n".into()] {
            assert_eq!(all.out_of_step(tool, Some(&spoilt)), Some(OutOfStep::Otherwise), "{spoilt}");
        }
    }
}

#[test]
fn a_configuration_is_written_only_where_it_holds_a_rule() {
    let rust: Vec<(&str, &str)> = RUST.iter().map(|other| (*other, "")).collect();
    assert_eq!(walls("src", &rust).configuration(Tool::ImportLinter), None);
    assert_eq!(walls("src", &rust).out_of_step(Tool::ImportLinter, Some("left over")), None);
    let none = Walls::declare([], "src/syncs", "src/shared", RUST.map(PathBuf::from));
    assert_eq!(none.configuration(Tool::AstGrep), None, "no concept yet");
}

#[test]
fn a_configuration_left_over_is_out_of_step_until_it_is_removed() {
    let rust: Vec<(&str, &str)> = RUST.iter().map(|other| (*other, "")).collect();
    let all = walls("src", &rust);
    let text = all.configuration(Tool::AstGrep).unwrap();
    let none = Walls { concepts: BTreeSet::new(), ..all.clone() };
    let gone = OutOfStep::Folders(all.concepts.iter().cloned().collect());
    assert_eq!(none.out_of_step(Tool::AstGrep, Some(&text)), Some(gone));
    assert_eq!(none.out_of_step(Tool::AstGrep, Some(&format!("{text}#\r\n"))), Some(OutOfStep::Otherwise));
    assert_eq!(none.out_of_step(Tool::AstGrep, None), None, "nothing is there");
    assert_eq!(none.out_of_step(Tool::AstGrep, Some("rule: {}\n")), None, "it is somebody else's");
}

#[test]
fn the_head_of_a_configuration_gives_its_command_and_its_folders() {
    for (tool, root, file, command, folders) in [
        (
            Tool::AstGrep,
            "src",
            "src/main.rs",
            "ast-grep scan --rule .four-loops/walls/ast-grep.yml",
            "src/importing, src/photos, src/photos/album, src/run",
        ),
        (
            Tool::ImportLinter,
            "src/gallery",
            "src/gallery/run/__init__.py",
            "PYTHONPATH=src lint-imports .four-loops/walls/import-linter.ini",
            "src/gallery/importing, src/gallery/photos, src/gallery/photos/album, src/gallery/run",
        ),
    ] {
        let text = walls(root, &[(file, "")]).configuration(tool).unwrap();
        let first = text.lines().next().unwrap();
        assert_eq!(first, format!("# From the project's root, without an absolute path: {command}"));
        assert!(text.contains(&format!("\n# Concepts' folders: {folders}\n")), "{text}");
    }
}
