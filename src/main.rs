// SPDX-License-Identifier: EUPL-1.2
//! The entry point of four-loops, which only calls the synchronizations. Beside this file, each
//! folder holds one concept, but `syncs`, the reactions between concepts, and `shared`, the
//! values without meaning.

mod acceptance;
mod advice;
mod claim;
mod concept;
mod journal;
mod page;
mod question;
mod shared;
mod syncs;
mod wall;

fn main() -> std::process::ExitCode {
    syncs::main()
}
