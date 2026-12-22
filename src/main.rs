//! The entry point of four-loops, which only calls the synchronizations. Beside this file, each
//! folder holds one concept, but `syncs`, the reactions between concepts, and `shared`, the
//! values without meaning.

mod acceptance;
mod advice;
mod claim;
mod concept;
// The synchronizations that keep the journal come with the next part.
#[allow(dead_code)]
mod journal;
mod page;
mod question;
mod shared;
mod syncs;
mod wall;

fn main() -> std::process::ExitCode {
    syncs::main()
}
