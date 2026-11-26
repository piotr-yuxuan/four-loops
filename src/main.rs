//! The command line of four-loops, whose commands come with the modules that they drive.

use clap::Parser;

#[derive(Parser)]
#[command(name = "four-loops", version, about = "Keep a project's concepts clean while coding agents write its code")]
struct Cli {}

fn main() {
    Cli::parse();
}
