//! What the walls find, on the forms of import and on the table of `docs/reference/walls.md`.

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
                crate::run::finish::<u8>(&import.run);\n    <crate::run::Run as Clone>::clone(&import.run);\n}\n";
    assert_eq!(
        rust(text),
        ["2 crate::run::Run", "2 crate::photos::Photo", "5 crate::run::finish", "6 crate::run::Run",]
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
    let written =
        "macro_rules! ended {\n    ($($run:expr),*) => {\n        $(\n$crate::run::finish($run));*\n    };\n}\n";
    assert_eq!(rust(written), ["4 crate::run::finish"]);
    let uses = "cfg_if! {\n    if #[cfg(unix)] {\n        use crate::{\n            run::{Outcome as Ending, *},\n        parsing};\n    }\n}\n";
    assert_eq!(rust(uses), ["4 crate::run::Outcome", "4 crate::run::*"]);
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
    ] {
        assert_eq!(rust(text), [crossing], "{text}");
    }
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
         src/shared/. Do not copy the type."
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
