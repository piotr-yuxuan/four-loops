// SPDX-License-Identifier: EUPL-1.2
//! Whoever reads the output may stop before its end. Expectations come from `docs/reference/commands.md`.

mod common;

use common::{Project, QUESTION};

/// A project with a source, a question and a concept that awaits the owner, so that each command has something to
/// show.
fn project() -> Project {
    let project = Project::new();
    project.configure("");
    project.concept("shelf", &common::entry("Shelf"), None);
    project.write("src/shelf/mod.rs", "pub struct Shelf;\npub struct Book;\n");
    common::ask(&project, "one-shelf");
    project
}

#[test]
fn a_reader_that_closes_the_pipe_is_no_error() {
    let project = project();
    let starts = serde_json::json!({ "hook_event_name": "SubagentStart", "agent_type": "Explore" }).to_string();
    let commands: [(&[&str], &str); 9] = [
        (&["ask"], ""),
        (&["ask", "shelf"], ""),
        (&["check"], ""),
        (&["page"], ""),
        (&["journal"], ""),
        (&["hook", "claude"], &starts),
        (&["question", "show"], ""),
        (&["question", "ask", "two-shelves"], QUESTION),
        (&["question", "withdraw", "two-shelves"], ""),
    ];
    for (arguments, input) in commands {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let run = project.run_to(arguments, input, writer.into());
        assert_eq!((run.code(), run.stderr()), (0, String::new()), "{arguments:?}");
    }
    // What a command does beside showing is done all the same.
    assert_eq!(project.journal().pop().unwrap()["what"], "question withdrawn");
}

/// `/dev/full`, which only Linux has, is a disk without room.
#[cfg(target_os = "linux")]
#[test]
fn any_other_error_of_writing_is_told() {
    let full = std::fs::File::options().write(true).open("/dev/full").unwrap();
    let run = project().run_to(&["ask"], "", full.into());
    assert_ne!(run.code(), 0);
    assert!(run.stderr().contains("No space left on device"), "{}", run.stderr());
}
