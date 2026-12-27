// SPDX-License-Identifier: EUPL-1.2
//! Tells cargo to build again when a file is added to what `src/syncs/template.rs` embeds: `include_dir` tells
//! it of the files that it found, and of no other.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=template");
    println!("cargo:rerun-if-changed=.claude/skills");
}
