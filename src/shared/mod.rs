//! Values without meaning, which any concept may use: days, paths, digests, lines typed, sentences, files
//! written whole, the words of names, the syntax trees of sources with the names at their top level, and where
//! git keeps a repository.

pub mod day;
pub mod digest;
pub mod file;
// Its callers, the synchronizations that keep the journal, come with the next part.
#[allow(dead_code)]
pub mod git;
pub mod line;
pub mod name;
pub mod path;
pub mod sentence;
pub mod source;
