//! The entry point of four-loops, which only calls the synchronizations. Beside this file, each
//! folder holds one concept, but `syncs`, the reactions between concepts, and `shared`, the
//! values without meaning.

// The plans that fill the concepts' folders come one after another: the last of them, plan 033,
// removes this line, and the compiler then finds what nothing uses.
#![allow(dead_code, unused_imports)]

mod acceptance;
mod advice;
mod claim;
mod concept;
mod page;
mod question;
mod shared;
mod syncs;
mod wall;

fn main() -> std::process::ExitCode {
    syncs::main()
}
