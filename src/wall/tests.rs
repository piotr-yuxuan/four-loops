// SPDX-License-Identifier: EUPL-1.2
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
    let texts = || sources.iter().map(|(file, text)| (Path::new(*file), *text));
    walls(root, sources).knowing(texts()).verify(texts())
}

/// The crossings of a file, each as `<line> <import>`, in a project whose other files import nothing.
fn crossings(root: &str, others: &[&str], file: &str, text: &str) -> Vec<String> {
    let mut sources: Vec<(&str, &str)> = others.iter().map(|other| (*other, "")).collect();
    sources.push((file, text));
    let verified = verify(root, &sources);
    let shown = verified.crossings.iter().map(|crossing| {
        assert_eq!(crossing.file, file);
        format!("{} {}", crossing.line, crossing.path)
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

const CLOJURE: [(&str, &str); 10] = [
    ("src/gallery.clj", "(ns gallery)"),
    ("src/gallery/run.clj", "(ns gallery.run)"),
    ("src/gallery/run/session.cljc", "(ns gallery.run.session)"),
    ("src/gallery/importing/session.clj", "(ns gallery.importing.session)"),
    ("src/gallery/photos/core.clj", "(ns gallery.photos.core)"),
    ("src/gallery/photos/album/print_all.clj", "(ns gallery.photos.album.print-all)"),
    ("src/gallery/syncs.clj", "(ns gallery.syncs)"),
    ("src/gallery/shared/ids.clj", "(ns gallery.shared.ids)"),
    ("src/gallery/parsing.clj", "(ns gallery.parsing)"),
    ("java/gallery/run/Timer.java", "package gallery.run; public class Timer {}"),
];

/// The crossings of `src/gallery/importing/reader.clj`, each as `<line> <import>`.
fn clojure(text: &str) -> Vec<String> {
    let mut sources = CLOJURE.to_vec();
    sources.push(("src/gallery/importing/reader.clj", text));
    let verified = verify("src/gallery", &sources);
    verified.crossings.iter().map(|crossing| format!("{} {}", crossing.line, crossing.path)).collect()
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
    assert_eq!(
        verify("src", &once).to_string(),
        "2 files and 1 import read, 1 file in no concept's folder: src/main.rs"
    );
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

/// What `ns` brings in, and the functions of the same names.
#[test]
fn a_namespace_that_is_required_crosses() {
    let ns = "(ns gallery.importing.reader\n  \"Reads.\"\n  (:require [clojure.string :as string]\n            [gallery.run :as run :refer [start]]\n            \
              gallery.photos.core\n            [gallery.importing.session :as session]\n            [gallery.parsing :as parsing]\n            \
              [gallery.shared.ids])\n  (:use gallery.syncs)\n  (:require-macros [gallery.run.session]))\n";
    assert_eq!(clojure(ns), ["4 gallery.run", "5 gallery.photos.core", "9 gallery.syncs", "10 gallery.run.session"]);
    assert_eq!(
        clojure("(require '[gallery.run :as run] 'gallery.photos.core)\n"),
        ["1 gallery.run", "1 gallery.photos.core"]
    );
    assert_eq!(
        clojure("(use 'gallery.run)\n(require 'gallery.photos.album.print-all)\n").len(),
        2,
        "`-` is `_` in a path"
    );
    assert_eq!(clojure("(ns a (:require [gallery.run :as-alias run]))\n(= ending ::run/failed)\n"), ["1 gallery.run"]);
    // Where a namespace is named and nothing else can be, it may be of one word.
    for text in ["(ns a (:require [run :as run]))", "(ns a (:require run))", "(require '[run :as run])", "(use 'run)"] {
        let sources = [("src/run/core.clj", "(ns run)"), ("src/importing/reader.clj", text)];
        assert_eq!(verify("src", &sources).crossings.len(), 1, "{text}");
    }
}

#[test]
fn each_name_after_a_prefix_is_an_import() {
    let vector = "(ns a (:require [gallery [run :as run]\n [photos.core]\n parsing]))\n";
    assert_eq!(clojure(vector), ["1 gallery.run", "2 gallery.photos.core"]);
    assert_eq!(clojure("(ns a (:use (gallery run syncs)))\n"), ["1 gallery.run", "1 gallery.syncs"]);
    assert_eq!(clojure("(require '(gallery run syncs))\n"), ["1 gallery.run", "1 gallery.syncs"]);
    // Without a quote, it is no name but the value of one, or a call.
    assert_eq!(clojure("(require [gallery run] (known gallery.run/all))\n"), ["1 gallery.run/all"]);
}

/// Every branch is read, as if it stood in the place of the conditional.
#[test]
fn a_reader_conditional_hides_no_import() {
    for text in [
        "(ns a (:require [gallery.run #?@(:cljs [:include-macros true])]))\n",
        "(ns a (:require [gallery.run #?(:clj :refer :cljs :refer-macros) [start]]))\n",
        "(ns a (:require #?(:clj [gallery.run :as run])))\n",
        "(ns a #?(:clj (:require [gallery.run :as run])))\n",
        "(ns a (:require #?@(:clj [[gallery.run :as run]])))\n",
        "#?(:clj (ns a (:require [gallery.run :as run])) :cljs (ns a))\n",
    ] {
        assert_eq!(clojure(text), ["1 gallery.run"], "{text}");
    }
    let declared = [
        (
            "src/gallery/run/core.cljc",
            "#?(:clj (ns gallery.run.core) :cljs (ns gallery.run.core (:require [cljs.js])))",
        ),
        ("src/gallery/importing/reader.clj", "(ns a (:require [gallery.run.core]))"),
    ];
    assert_eq!(verify("src/gallery", &declared).crossings.len(), 1);
}

#[test]
fn a_dotted_symbol_counts_wherever_it_stands() {
    let text = "(defn end [run]\n  (gallery.run/finish run)\n  #'gallery.run/finish\n  `(gallery.run/finish ~run)\n  \
                (map 'gallery.photos.core/title [])\n  (in-ns 'gallery.run)\n  ^gallery.run.Outcome run)\n";
    let expected = [
        "2 gallery.run/finish",
        "3 gallery.run/finish",
        "4 gallery.run/finish",
        "5 gallery.photos.core/title",
        "6 gallery.run",
        "7 gallery.run.Outcome",
    ];
    assert_eq!(clojure(text), expected);
    // Of one word, nothing tells it from an alias; of another library, it leads nowhere.
    assert_eq!(clojure("(run/finish) (gallery/run) (clojure.string/trim s) (.close w) (gallery.other/x)\n"), [""; 0]);
}

/// By the entry of Wall: a keyword with the whole, dotted name of a namespace.
#[test]
fn a_keyword_with_the_whole_name_of_a_namespace_crosses() {
    assert_eq!(clojure("(when (= ending :gallery.run/failed) (retry))\n"), ["1 :gallery.run/failed"]);
    assert_eq!(clojure("#:gallery.run{:ending 1}\n"), ["1 #:gallery.run"]);
    assert_eq!(clojure("(let [{:keys [gallery.run/ending]} run] ending)\n"), ["1 gallery.run/ending"]);
    assert_eq!(clojure("(let [{:gallery.run/keys [ending]} run] ending)\n"), ["1 :gallery.run/keys"]);
    let user = [
        ("src/user.clj", "(ns user)"),
        ("src/run/core.clj", "(ns run)"),
        ("src/importing/reader.clj", ":user/name :run/failed ::run/failed ::failed :failed #::run{:a 1} :x.y/z"),
    ];
    assert_eq!(verify("src", &user).to_string().split(',').next(), Some("3 files and 0 imports read"));
}

/// A class leads to the source in Java that declares it, else to the namespace that does.
#[test]
fn a_class_leads_to_what_declares_it() {
    for text in [
        "(ns a (:import (gallery.run Outcome)))\n",
        "(ns a (:import gallery.run.Outcome))\n",
        "(ns a (:import [gallery.run Outcome]))\n",
        "(import 'gallery.run.Outcome)\n",
        "(import '(gallery.run Outcome))\n",
        "(import gallery.run.Outcome)\n",
        "(ns a (:import (gallery.run Outcome$Builder)))\n",
    ] {
        assert_eq!(clojure(text)[0].split('$').next(), Some("1 gallery.run.Outcome"), "{text}");
    }
    assert_eq!(clojure("(ns a (:import (gallery.run Outcome Run) (java.util UUID)))\n").len(), 2);
    let forms = "(gallery.run.Outcome. 1)\n(gallery.run.Outcome/create)\n#gallery.run.Outcome{:a 1}\n";
    assert_eq!(clojure(forms).len(), 3);
    // `Timer` is written in Java, in a folder that is no concept's, though the namespace of its package is Run's.
    assert_eq!(clojure("(ns a (:import (gallery.run Timer)))\n(gallery.run.Timer. 1)\n"), [""; 0]);
    let within = [
        ("src/gallery/run/Timer.java", ""),
        ("src/gallery/importing/reader.clj", "(ns a (:import (gallery.run Timer)))"),
    ];
    let verified = verify("src/gallery", &within);
    assert_eq!((verified.crossings.len(), verified.to_string().starts_with("1 file and 1 import read")), (1, true));
}

#[test]
fn what_is_thrown_away_or_written_in_a_text_imports_nothing() {
    let text = "(comment (require '[gallery.run :as run]) gallery.run/start)\n#_(gallery.run/start)\n; gallery.run/start\n\
                \"gallery.run/start\"\n(ns a \"gallery.run\" (:require #_[gallery.run :as run] [clojure.set]))\n";
    assert_eq!(clojure(text), [""; 0]);
}

/// Only Clojure's own `import` and `comment` are read as such.
#[test]
fn a_method_or_a_function_of_the_same_name_is_code() {
    for text in [
        "(reify Imports (import [_ rows] (gallery.run/start rows)))\n",
        "(defrecord Remark [] Commenting (comment [this text] (gallery.run/start text)))\n",
        "(import db gallery.run/schema)\n",
        "(import (:body request) {:then gallery.run/start})\n",
        "(import (known rows gallery.run/start))\n",
        "(import (known gallery.run))\n",
        "(require db 'gallery.run/start)\n",
        "(use db '(gallery.run/start rows))\n",
    ] {
        assert_eq!(clojure(text).len(), 1, "{text}");
    }
    // At the top level it is no method, a branch standing in the place of its conditional; nor are parameters a class.
    for text in [
        "(comment [run] (gallery.run/start run))\n",
        "#?(:clj (comment [run] (gallery.run/start run)))\n",
        "#?@(:clj [(comment [run] (gallery.run/start run))])\n",
    ] {
        assert_eq!(clojure(text), [""; 0], "{text}");
    }
    for text in ["(import [gallery.run Outcome])\n", "(try (import [gallery.run Outcome]) (catch Exception _ nil))\n"] {
        assert_eq!(clojure(text), ["1 gallery.run.Outcome"], "{text}");
    }
    let method = ("src/importing/reader.clj", "(reify Imports (import [run rows] rows))");
    assert_eq!(verify("src", &[("src/run/core.clj", "(ns run)"), method]).crossings, []);
}

#[test]
fn a_namespace_is_found_by_its_ns_the_nearest_first() {
    let importing = ("src/gallery/importing/reader.clj", "(ns a (:require [example.server]))");
    // No path tells which namespace this is.
    let elsewhere = [("src/gallery/run/any.clj", "(ns example.server)"), importing];
    assert_eq!(verify("src/gallery", &elsewhere).crossings.len(), 1);
    // Two others declare it, and both come first by their paths; one is Importing's.
    let others =
        [("examples/server.clj", "(ns example.server)"), ("src/gallery/importing/a.clj", "(ns example.server)")];
    let run = ("src/gallery/run/reader.clj", "(ns a (:require [example.server]))");
    let several = verify("src/gallery", &[others[0], others[1], elsewhere[0], run]);
    assert_eq!((several.crossings.len(), several.imports), (0, 1), "one import, to the file beside it");
    assert_eq!(
        verify("src/gallery", &[others[0], others[1], run]).crossings.len(),
        1,
        "to Importing's, which is nearer"
    );
    // The same number of folders apart: the first by its path, which is Photos' and not Run's.
    let even = [("src/gallery/photos/s.clj", "(ns example.server)"), elsewhere[0], importing];
    assert!(verify("src/gallery", &even).said[0].contains("between importing and photos"));
    for before in
        ["(comment\n(ns old.name)\n)\n", "#_\n(ns old.name)\n", "\"\n(ns old.name)\n\"\n", "; (ns old.name)\n"]
    {
        let text = format!("{before}(ns example.server)\n");
        let verified = verify("src/gallery", &[("src/gallery/run/any.clj", &text), importing]);
        assert_eq!(verified.crossings.len(), 1, "{before}");
    }
}

/// `gallery.run` can be loaded from `src/gallery/run.clj` alone, so that this file lies in Run's folder as it is.
#[test]
fn clojure_code_beside_its_folder_lies_in_it() {
    let run = ("src/gallery/run.clj", "(ns gallery.run (:require [gallery.importing.reader]))");
    let importing = ("src/gallery/importing/reader.clj", "(ns gallery.importing.reader (:require [gallery.run]))");
    let verified = verify("src/gallery", &[run, importing]);
    let files: Vec<&str> = verified.crossings.iter().map(|crossing| crossing.file.as_str()).collect();
    assert_eq!((files, verified.notes.len()), (vec![run.0, importing.0], 0));
    assert_eq!(verified.to_string(), "2 files and 2 imports read, 0 files in no concept's folder");
    let session = ("src/gallery/run/session.clj", "(ns gallery.run.session (:require [gallery.run]))");
    assert_eq!(verify("src/gallery", &[("src/gallery/run.clj", "(ns gallery.run)"), session]).crossings, []);
    // The synchronizations may import all, and nobody them.
    let syncs = ("src/gallery/syncs.clj", "(ns gallery.syncs (:require [gallery.run] [gallery.importing.reader]))");
    assert_eq!(verify("src/gallery", &[syncs, ("src/gallery/run.clj", "(ns gallery.run)")]).crossings, []);
}

/// No file of Clojure stands for the root: each lies where its path says.
#[test]
fn clojure_has_no_root() {
    let core = ("src/gallery/core.clj", "(ns gallery.core (:require [gallery.run]))");
    let sources =
        [core, CLOJURE[0], CLOJURE[1], ("src/gallery/importing/reader.clj", "gallery.core/start gallery.x/y")];
    let verified = verify("src/gallery", &sources);
    assert_eq!(verified.crossings, []);
    assert_eq!(verified.elsewhere, ["src/gallery/core.clj", "src/gallery.clj"]);
}

#[test]
fn a_namespace_of_a_proposed_concept_will_cross() {
    let sources = [
        ("src/gallery/later.clj", "(ns gallery.later (:require [gallery.run]))"),
        ("src/gallery/run/core.clj", "(ns gallery.run)"),
    ];
    let texts = || sources.iter().map(|(file, text)| (Path::new(*file), *text));
    let walls = walls("src/gallery", &sources).proposing([PathBuf::from("src/gallery/later")]).knowing(texts());
    let verified = walls.verify(texts());
    assert_eq!((verified.crossings.len(), verified.notes.len()), (0, 1));
    assert!(verified.notes[0].contains("once the owner accepts later"), "{:?}", verified.notes);
}

/// A crate in Rust is compiled to a module of Python, and a folder of Clojure never is.
#[test]
fn a_folder_is_a_module_of_python_by_what_it_holds() {
    let package = ("src/gallery/__init__.py", "");
    let file = |text| ("src/gallery/importing/session.py", text);
    let count = |sources: &[(&str, &str)]| {
        let verified = verify("src/gallery", sources);
        (verified.imports, verified.crossings.len())
    };
    let native = ("src/gallery/native/lib.rs", "");
    assert_eq!(count(&[package, native, file("from gallery import native\n")]), (1, 0));
    assert_eq!(count(&[package, ("src/gallery/run/lib.rs", ""), file("from gallery import run\n")]), (1, 1));
    let (clojure, python) = (("src/web/a.clj", ""), ("src/web/b/c.py", ""));
    assert_eq!(count(&[package, clojure, file("import web\n")]), (0, 0), "another library's");
    assert_eq!(count(&[package, clojure, python, file("import web\n")]), (1, 0));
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
        verify("src", &sources).said.remove(0)
    };
    assert_eq!(
        said("src/importing/session.rs", "crate::run::Outcome"),
        "src/importing/session.rs:2: `crate::run::Outcome` crosses the wall between importing and run. A reaction \
         of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a \
         meaning stays where it is, and a synchronization hands it over. Do not copy the type."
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
         only passes on is imported from where it lies, and the walls stand there too. What it holds belongs to the concept whose meaning it has; \
         if it is a name or a value without meaning, in src/shared/; if it is a reaction, in src/syncs/. Do not copy the type."
    );
}

#[test]
fn imports_from_one_place_to_another_make_one_line() {
    let sources = [
        ("src/main.rs", ""),
        ("src/importing/mod.rs", "use crate::run::{Outcome, Run};\nuse crate::photos::Album;\nuse crate::run::Step;\n"),
        ("src/importing/session.rs", "use crate::run::Outcome;\n\nfn a(_: crate::run::Run, _: crate::run::Run) {}\n"),
        ("src/importing/told.rs", "\n\nuse crate::run::Outcome;\n"),
        ("src/photos/mod.rs", ""),
        ("src/run/mod.rs", "use crate::importing::Session;\n"),
    ];
    let verified = verify("src", &sources);
    assert_eq!(
        verified.said,
        [
            "src/importing/mod.rs:1: 6 imports cross the wall between importing and run: `crate::run::Outcome`, \
             `crate::run::Run`, :3 `crate::run::Step`, src/importing/session.rs:1 `crate::run::Outcome`, :3 \
             `crate::run::Run`, src/importing/told.rs:3 `crate::run::Outcome`. A reaction of one to the other belongs in \
             src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, \
             and a synchronization hands it over. Do not copy the type.",
            "src/importing/mod.rs:2: `crate::photos::Album` crosses the wall between importing and photos.",
            "src/run/mod.rs:1: `crate::importing::Session` crosses the wall between run and importing.",
        ]
    );
    assert_eq!(verified.notes, [""; 0]);
}

#[test]
fn the_lines_that_share_an_advice_stand_together_and_the_first_bears_it() {
    let sources = [
        ("src/main.rs", ""),
        (
            "src/importing/mod.rs",
            "use crate::run::Run;\nuse crate::Limit;\nuse crate::Outcome;\nuse crate::photos::Album;\n",
        ),
        ("src/photos/mod.rs", "use crate::syncs::hook;\n"),
        ("src/run/mod.rs", "use crate::syncs::hook;\n"),
        ("src/shared/mod.rs", "use crate::run::Run;\nuse crate::photos::Album;\n"),
        ("src/syncs/mod.rs", ""),
    ];
    let said = verify("src", &sources).said;
    let starts = [
        "src/importing/mod.rs:1: `crate::run::Run` crosses the wall between importing and run. A reaction of one to",
        "src/importing/mod.rs:4: `crate::photos::Album` crosses the wall between importing and photos.",
        "src/importing/mod.rs:2: 2 imports go round the walls, through the root, src/main.rs: `crate::Limit`, :3 \
         `crate::Outcome`. What the root only passes on is imported from where it lies, and the walls stand there too. ",
        // What is said of one concept is said of each.
        "src/photos/mod.rs:1: `crate::syncs::hook` crosses the wall between photos and the synchronizations. What takes \
         part in a reaction belongs in src/syncs/, which hands photos what it needs. Do not copy the type.",
        "src/run/mod.rs:1: `crate::syncs::hook` crosses the wall between run and the synchronizations. What takes part \
         in a reaction belongs in src/syncs/, which hands run what it needs. Do not copy the type.",
        "src/shared/mod.rs:1: `crate::run::Run` crosses the wall between the shared folder and run. The shared folder \
         knows no concept: what needs the meaning of run belongs in src/run/, or",
        "src/shared/mod.rs:2: `crate::photos::Album` crosses the wall between the shared folder and photos. The shared \
         folder knows no concept: what needs the meaning of photos belongs in src/photos/, or",
    ];
    assert_eq!(said.len(), starts.len(), "{said:#?}");
    assert!(said.iter().zip(starts).all(|(line, start)| line.starts_with(start)), "{said:#?}");
    assert!(said[1].ends_with(" photos."), "{said:#?}");
}

#[test]
fn what_crosses_now_and_what_will_make_two_lines() {
    let sources = [
        ("src/main.rs", ""),
        ("src/run/mod.rs", "use crate::photos::Album;\nuse crate::queue::Queue;\nuse crate::queue::Turn;\n"),
        ("src/photos/mod.rs", ""),
        ("src/queue/mod.rs", "use crate::late::Late;\nuse crate::late::Later;\n"),
        ("src/late/mod.rs", ""),
    ];
    let walls = walls("src", &sources).proposing(["src/queue", "src/late"].map(PathBuf::from));
    let verified = walls.verify(sources.iter().map(|(file, text)| (Path::new(*file), *text)));
    let advice = "A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in \
                  src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy \
                  the type.";
    let crosses = "src/run/mod.rs:1: `crate::photos::Album` crosses the wall between run and photos.";
    assert_eq!(verified.said, [format!("{crosses} {advice}")]);
    let ahead = "src/run/mod.rs:2: 2 imports will cross the wall between run and queue once the owner accepts queue: \
                 `crate::queue::Queue`, :3 `crate::queue::Turn`.";
    let last = "src/queue/mod.rs:1: 2 imports will cross the wall between queue and late once the owner accepts both: \
                `crate::late::Late`, :2 `crate::late::Later`.";
    assert_eq!(verified.notes, [format!("{ahead} {advice}"), last.to_owned()]);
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
    let elsewhere = "1 file in no concept's folder: src/main.rs";
    assert_eq!(verify("src", &sources).to_string(), format!("4 files and 2 imports read, {elsewhere}"));
    assert_eq!(verify("src", &sources[..1]).to_string(), format!("1 file and 0 imports read, {elsewhere}"));
}

/// Of more, which wait to be moved, the number alone is given.
#[test]
fn three_files_in_no_concepts_folder_are_named_at_most() {
    let sources = ["src/a.rs", "src/b.rs", "src/c.rs", "src/d.rs"].map(|file| (file, ""));
    let three = "3 files and 0 imports read, 3 files in no concept's folder: src/a.rs, src/b.rs, src/c.rs";
    assert_eq!(verify("src", &sources[..3]).to_string(), three);
    assert_eq!(verify("src", &sources).to_string(), "4 files and 0 imports read, 4 files in no concept's folder");
}

/// Writes a project of these sources in a scratch folder, with the walls' configuration.
fn written(root: &str, sources: &[(&str, &str)]) -> tempfile::TempDir {
    let project = tempfile::tempdir().unwrap();
    let configuration = walls(root, sources).configuration().unwrap();
    for (file, text) in sources.iter().chain([&(CONFIGURATION, configuration.as_str())]) {
        let file = project.path().join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    project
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
    let text = walls("src/gallery", &sources).configuration().unwrap();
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
    let text = walls("src", &sources).configuration().unwrap();
    assert!(text.contains("root_packages =\n    importing\n    run\n") && !text.contains("-root]"), "{text}");
    let alone = walls("src", &sources[..1]);
    assert_eq!(alone.configuration(), None, "nothing to forbid");
}

/// import-linter refuses a contract that names a module below none of its root packages, and sees no folder without an
/// `__init__.py`.
#[test]
fn synchronizations_at_the_top_are_a_root_package_when_they_are_a_package() {
    for (syncs, roots) in
        [("syncs/__init__.py", "gallery\n    shared\n    syncs"), ("syncs/on_run.py", "gallery\n    shared")]
    {
        let packages =
            ["gallery", "gallery/run", "gallery/importing", "shared"].map(|name| format!("{name}/__init__.py"));
        let sources = packages.iter().map(String::as_str).chain([syncs]).map(|file| Path::new("src").join(file));
        let concepts = ["src/gallery/run", "src/gallery/importing"].map(PathBuf::from);
        let text = Walls::declare(concepts, "src/syncs", "src/shared", sources).configuration().unwrap();
        assert!(text.contains(&format!("root_packages =\n    {roots}\n\n")), "{text}");
    }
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
            let round = matches!(crossing.to, Place::Root(_));
            // What a nested folder breaks, the folder that holds it breaks too.
            format!("{folder} {}", if round { "does not go round" } else { "imports no other" })
        })
        .collect();
    let project = written("src/gallery", &sources);
    let output = Command::new("uvx")
        .args(["--from", "import-linter==2.18", "lint-imports", "--no-cache", CONFIGURATION])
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
fn a_configuration_is_written_only_where_it_holds_a_rule() {
    assert_eq!(walls("src", &RUST.map(|other| (other, ""))).configuration(), None);
    let none = Walls::declare([], "src/gallery/syncs", "src/gallery/shared", PYTHON.map(PathBuf::from));
    assert_eq!(none.configuration(), None, "no concept yet");
}

#[test]
fn the_head_of_the_configuration_gives_its_command() {
    let text = walls("src/gallery", &[("src/gallery/run/__init__.py", "")]).configuration().unwrap();
    let command = "PYTHONPATH=src lint-imports .four-loops/walls/import-linter.ini";
    assert_eq!(text.lines().next().unwrap(), format!("# From the project's root: {command}"));
}

/// Tells what the walls say of any project, whose concepts' folders are taken for accepted: `WALLS_OF=<root>
/// WALLS_AROUND="<folder> <folder>" cargo test --release --locked -- --ignored --nocapture walls_of_a_project`.
#[test]
#[ignore = "reads a project that WALLS_OF names"]
fn walls_of_a_project() {
    let named = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is to be set"));
    let root = PathBuf::from(named("WALLS_OF"));
    let files = crate::shared::file::below(&root).unwrap();
    let files: Vec<PathBuf> = files.iter().map(|file| file.strip_prefix(&root).unwrap().to_owned()).collect();
    let sources = files.iter().filter(|file| Language::of(file).is_some());
    let texts: Vec<(&PathBuf, String)> =
        sources.map(|file| (file, String::from_utf8_lossy(&std::fs::read(root.join(file)).unwrap()).into())).collect();
    let texts = || texts.iter().map(|(file, text)| (file.as_path(), text.as_str()));
    let around = named("WALLS_AROUND");
    let walls = Walls::declare(around.split(' ').map(PathBuf::from), "syncs", "shared", files.clone()).knowing(texts());
    let verified = walls.verify(texts());
    for Crossing { file, line, path, from, to } in &verified.crossings {
        println!("{file}:{line}: {path} | {} -> {}", walls.name(from), walls.name(to));
    }
    println!("{} files, {} imports, {} crossings", verified.files, verified.imports, verified.crossings.len());
}
