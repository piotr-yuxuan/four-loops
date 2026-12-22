//! Source files: the language of one, by its name, and the syntax tree of its text.

use std::path::Path;

use tree_sitter::{Parser, Tree};

/// A language whose sources four-loops reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Language {
    Rust,
    Python,
}

impl Language {
    /// The language of a file, by the end of its name.
    pub fn of(file: &Path) -> Option<Language> {
        match file.extension()?.to_str()? {
            "rs" => Some(Language::Rust),
            "py" => Some(Language::Python),
            _ => None,
        }
    }

    /// The syntax tree of a text. Of one that does not parse, it holds what could be read.
    pub fn tree(self, text: &str) -> Tree {
        let grammar = match self {
            Language::Rust => tree_sitter_rust::LANGUAGE,
            Language::Python => tree_sitter_python::LANGUAGE,
        };
        let mut parser = Parser::new();
        parser.set_language(&grammar.into()).expect("the grammar is of the parser's version");
        parser.parse(text, None).expect("a parser with a language and no deadline gives a tree")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_language_is_told_by_the_name_of_the_file() {
        for (file, language) in [
            ("src/run/mod.rs", Some(Language::Rust)),
            ("gallery/run/__init__.py", Some(Language::Python)),
            ("src/run/CONCEPT.md", None),
            ("Makefile", None),
        ] {
            assert_eq!(Language::of(Path::new(file)), language, "{file}");
        }
    }

    #[test]
    fn each_language_is_read_by_its_own_grammar() {
        for (language, text) in [(Language::Rust, "use crate::run;\n"), (Language::Python, "from gallery import run\n")]
        {
            assert!(!language.tree(text).root_node().has_error(), "{language:?}");
        }
        assert!(Language::Python.tree("use crate::run;\n").root_node().has_error());
    }
}
