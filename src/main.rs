//! The entry point of four-loops, which only calls the synchronizations. Beside this file, each
//! folder holds one concept, but `syncs`, the reactions between concepts, and `shared`, the
//! values without meaning.

mod acceptance;
mod advice;
mod claim;
mod concept;
// The verb that shows the journal comes with the next commits.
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
