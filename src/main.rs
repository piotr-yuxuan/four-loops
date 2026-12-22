//! The entry point of four-loops, which only calls the synchronizations. Beside this file, each
//! folder holds one concept, but `syncs`, the reactions between concepts, and `shared`, the
//! values without meaning.

mod acceptance;
#[allow(dead_code)] // Its synchronization comes with the next commit.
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
