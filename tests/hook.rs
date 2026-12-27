// SPDX-License-Identifier: EUPL-1.2
//! The hook as Claude Code runs it: `four-loops hook claude` reads one JSON object on standard input, as Claude
//! Code documents its events, and answers with one JSON object, or nothing. What it answers is that of
//! `docs/reference/hook.md`.

mod common;

use common::Project;
use serde_json::{Value, json};

/// A project with one concept, *Run*, below `src/`.
fn project() -> Project {
    let project = Project::new();
    project.configure("");
    project.concept("run", &common::entry("Run"), None);
    project
}

/// A call of each editing tool on a file, a path from the project's root.
fn edits(project: &Project, path: &str) -> Vec<Value> {
    let file = project.root().join(path);
    vec![
        project.call("Edit", json!({ "file_path": file, "old_string": "a", "new_string": "b", "replace_all": false })),
        project.call("Write", json!({ "file_path": file, "content": "# Run\n" })),
    ]
}

/// The reason of an answer that refuses the call.
#[track_caller]
fn refused(project: &Project, input: &Value) -> String {
    let answer = project.hook(input).unwrap_or_else(|| panic!("silence on {input}"));
    let output = &answer["hookSpecificOutput"];
    assert_eq!((&output["hookEventName"], &output["permissionDecision"]), (&json!("PreToolUse"), &json!("deny")));
    let reason = output["permissionDecisionReason"].as_str().expect("a reason");
    reason.strip_prefix("four-loops: ").expect("the reason says who speaks").to_owned()
}

/// The context that an answer gives, which decides nothing.
#[track_caller]
fn told(project: &Project, input: &Value) -> String {
    let answer = project.hook(input).unwrap_or_else(|| panic!("silence on {input}"));
    let output = &answer["hookSpecificOutput"];
    assert_eq!((&output["hookEventName"], output.get("permissionDecision")), (&input["hook_event_name"], None));
    let context = output["additionalContext"].as_str().expect("a context");
    context.strip_prefix("four-loops: ").expect("the context says who speaks").to_owned()
}

/// Asserts that the hook says nothing of any edit of these files.
#[track_caller]
fn free(project: &Project, paths: &[&str]) {
    for input in paths.iter().flat_map(|path| edits(project, path)) {
        assert_eq!(project.hook(&input), None, "{input}");
    }
}

fn bash(project: &Project, command: &str) -> Value {
    project.call("Bash", json!({ "command": command, "description": "Runs a command" }))
}

/// Asserts that each command is refused as one that writes a file of the owner's or of four-loops, whichever it
/// names, with what the agent is to do instead there.
#[track_caller]
fn refuses_writing(project: &Project, commands: &[&str]) {
    let entry = ["only the owner changes an entry", "CONCEPT.proposed.md", "four-loops accept"];
    // A clone holds what git holds: a question that was just asked comes once it is committed.
    let kept = ["four-loops alone writes .four-loops/", "four-loops question", "commit, then run `git clone`"];
    for command in commands {
        let reason = refused(project, &bash(project, command));
        let (said, unsaid) = if command.contains(".four-loops") { (kept, entry) } else { (entry, kept) };
        assert!(said.iter().all(|words| reason.contains(words)), "{command}: {reason}");
        assert!(!unsaid.iter().any(|words| reason.contains(words)), "{command}: {reason}");
    }
}

/// Asserts that the hook says nothing of each command.
#[track_caller]
fn silent(project: &Project, commands: &[&str]) {
    for command in commands {
        assert_eq!(project.hook(&bash(project, command)), None, "{command}");
    }
}

#[test]
fn each_editing_tool_is_refused_an_entry_and_its_claims() {
    let project = project();
    // Whether the file is there or not, a new concept's included, and however its path is written.
    for (path, proposal) in [
        ("src/run/CONCEPT.md", "src/run/CONCEPT.proposed.md"),
        ("src/run/CONCEPT.als", "src/run/CONCEPT.proposed.als"),
        ("src/deep/new shelf/CONCEPT.md", "src/deep/new shelf/CONCEPT.proposed.md"),
        ("src/other/../run/./CONCEPT.md", "src/run/CONCEPT.proposed.md"),
    ] {
        let folder = proposal.rsplit_once('/').unwrap().0;
        let command = format!("cd '{}' && four-loops accept '{folder}'", project.root().display());
        for input in edits(&project, path) {
            let reason = refused(&project, &input);
            assert!(reason.contains(proposal) && reason.contains(&command), "{input}: {reason}");
        }
    }
}

#[test]
fn a_path_from_the_current_folder_is_refused_too() {
    let project = project();
    let mut input = project.call("Write", json!({ "file_path": "CONCEPT.md", "content": "# Run\n" }));
    input["cwd"] = json!(project.root().join("src/run"));
    assert!(refused(&project, &input).contains("src/run/CONCEPT.proposed.md"));
}

/// The project is that of the edited file: a session may start in another.
#[test]
fn an_entry_of_another_worktree_is_refused_from_the_primary_checkout() {
    let project = project();
    project.commit("Write the settings");
    project.git(&["worktree", "add", "-q", ".worktree/loan", "-b", "loan"]);
    let reason = refused(&project, &edits(&project, ".worktree/loan/src/run/CONCEPT.md")[0]);
    assert!(reason.contains("/.worktree/loan' && four-loops accept 'src/run'"), "{reason}");
}

#[test]
fn what_four_loops_writes_is_refused() {
    let project = project();
    for path in [".four-loops/accepted/run.toml", ".four-loops/questions/run-ends-once.toml", ".four-loops/note.txt"] {
        for input in edits(&project, path) {
            let reason = refused(&project, &input);
            assert!(reason.contains("four-loops alone writes") && reason.contains(path), "{reason}");
        }
    }
}

#[test]
fn a_proposal_is_free() {
    free(&project(), &["src/run/CONCEPT.proposed.md", "src/run/CONCEPT.proposed.als", "src/new/CONCEPT.proposed.md"]);
}

#[test]
fn a_concept_file_outside_the_concepts_folder_is_free() {
    let project = project();
    let outside = ["docs/CONCEPT.md", "template/src/run/CONCEPT.als", "CONCEPT.md", "srcs/run/CONCEPT.md"];
    free(&project, &outside);
    free(&project, &["src/run/mod.rs", "src/run/CLAUDE.md", "src/run/MY-CONCEPT.md", "four-loops.toml", "AGENTS.md"]);
    // The settings say where the concepts are.
    project.write("four-loops.toml", "concepts = \"./docs/\"\nsyncs = \"src/syncs\"\nshared = \"src/shared\"\n");
    free(&project, &["src/run/CONCEPT.md"]);
    refused(&project, &edits(&project, "docs/run/CONCEPT.md")[0]);
}

/// That folder is no concept's, as `docs/reference/settings.md` says.
#[test]
fn a_concept_file_in_the_concepts_folder_itself_is_free() {
    let project = project();
    free(&project, &["src/CONCEPT.md", "src/CONCEPT.als"]);
    // But for a link, through which a tool would write an entry.
    std::os::unix::fs::symlink("run/CONCEPT.md", project.root().join("src/CONCEPT.md")).unwrap();
    for input in edits(&project, "src/CONCEPT.md") {
        refused(&project, &input);
    }
}

/// It is free to a tool that edits it: a shell's command leads on from there into the folder of a concept.
#[test]
fn a_shell_command_is_refused_a_concept_file_in_the_concepts_folder_itself() {
    let project = project();
    let src = format!("{}/src", project.root().display());
    refuses_writing(
        &project,
        &[
            // The file goes on, under its name.
            &format!("mv '{src}/CONCEPT.md' '{src}/run/'"),
            &format!("git mv -f '{src}/CONCEPT.als' '{src}/run/'"),
            // Where `src/album` is a link to `photos/album`, this is the entry of `src/photos`.
            &format!("sed -i 's/a reader/nobody/' '{src}/album/../CONCEPT.md'"),
            &format!("rm '{src}/album/../CONCEPT.md'"),
            // What is written there goes through the link.
            &format!("ln -s run/CONCEPT.md '{src}/CONCEPT.md'"),
            &format!("echo '# Run' > '{src}/CONCEPT.md'"),
        ],
    );
}

#[test]
fn a_project_without_settings_is_silent() {
    let project = Project::new();
    project.concept("run", &common::entry("Run"), None);
    free(&project, &["src/run/CONCEPT.md", ".four-loops/accepted/run.toml"]);
    silent(&project, &["rm src/run/CONCEPT.md", "four-loops accept run"]);
}

/// The cases of the reader of shell commands that four-loops 0.1 had, on the files that are now guarded.
#[test]
fn a_shell_command_that_writes_an_entry_is_refused() {
    let project = project();
    refuses_writing(
        &project,
        &[
            // Redirections.
            "echo x > src/run/CONCEPT.md",
            "echo x >> src/run/CONCEPT.als",
            "echo x >| src/run/CONCEPT.md",
            "ls 1> .four-loops/listing.txt",
            "cargo build 2> .four-loops/build.log",
            "cargo build &> .four-loops/build.log",
            "cargo build &>> .four-loops/build.log",
            "echo x >src/run/CONCEPT.md",
            "echo x > 'src/run/CONCEPT.md'",
            "echo x > \"$PWD/src/run/CONCEPT.md\"",
            // The folder that a command runs in is not known: the file's name is enough.
            "cd src/run && echo x > CONCEPT.md",
            // Commands that write their operands.
            "echo x | tee src/run/CONCEPT.md",
            "echo x | tee -a notes.txt src/run/CONCEPT.md",
            "rm -f src/run/CONCEPT.md",
            "rm -rf .four-loops",
            "touch src/run/CONCEPT.als",
            "truncate -s 0 .four-loops/accepted/run.toml",
            // Commands that write their destination.
            "cp draft.md src/run/CONCEPT.md",
            "mv src/run/CONCEPT.proposed.md src/run/CONCEPT.md",
            "mv draft.toml .four-loops/accepted/",
            "install -m 644 draft.md src/run/CONCEPT.md",
            "ln -s ../draft.md src/run/CONCEPT.md",
            "cp draft.md src/run/CONCEPT.md 2>/dev/null",
            "mv -t src/run /tmp/draft/CONCEPT.md",
            "cp -t src/run /tmp/draft/CONCEPT.md",
            "cp -vt src/run /tmp/draft/CONCEPT.md /tmp/draft/mod.rs",
            "cp --target-directory=src/run /tmp/draft/CONCEPT.md",
            "mv src/run/CONCEPT.md src/run/OLD.md",
            // sed and perl in place.
            "perl -pi -e 's/a/b/' src/run/CONCEPT.md",
            "perl -0777 -pi.bak -e 's/a/b/' src/run/CONCEPT.md",
            "sed -i 's/a/b/' src/run/CONCEPT.md",
            "sed -i.bak -e 's/a/b/' src/run/CONCEPT.md",
            "sed -Ei 's/a/b/' src/run/CONCEPT.md",
            "sed --in-place 's/a/b/' src/run/CONCEPT.als",
            // git.
            "git checkout -- src/run/CONCEPT.md",
            "git checkout HEAD~1 .four-loops",
            "git restore src/run/CONCEPT.als",
            "git -C . restore --source=HEAD~1 src/run/CONCEPT.md",
            "git -c core.quotePath=false restore src/run/CONCEPT.md",
            "git --git-dir .git --work-tree . checkout -- src/run/CONCEPT.md",
            "git -C .four-loops restore .",
            "git --work-tree=.four-loops checkout README.md",
            "git mv -f src/run/CONCEPT.proposed.md src/run/CONCEPT.md",
            "git rm src/run/CONCEPT.als",
            "git restore --staged --worktree src/run/CONCEPT.md",
            "git restore --staged -W src/run/CONCEPT.md",
            "git restore --staged -qW src/run/CONCEPT.md",
            // Every simple command of a line.
            "cargo test && rm src/run/CONCEPT.md",
            "cargo test || rm src/run/CONCEPT.md",
            "cd src; rm run/CONCEPT.md",
            "cargo test\nrm src/run/CONCEPT.md",
            "sleep 1 & rm src/run/CONCEPT.md",
            "(rm src/run/CONCEPT.md)",
            "if true; then rm src/run/CONCEPT.md; fi",
            "LANG=C /usr/bin/rm src/run/CONCEPT.md",
            // A word that touches a redirection is still an argument, and one that holds a `#` no comment.
            "rm src/run/CONCEPT.md>notes.txt",
            "rm draft#1.md src/run/CONCEPT.md",
            // A backslash keeps the next character as it is, and joins a line to the next.
            "rm src/run/CONCEPT\\.md",
            "rm \\\n src/run/CONCEPT.md",
            // It escapes a quote between double quotes alone.
            "rm \"a \\\"draft\\\".md\" src/run/CONCEPT.md && ls",
            "rm \"draft\\\\\" src/run/CONCEPT.md && ls",
            "rm 'draft\\' src/run/CONCEPT.md && ls",
            // A heredoc's body ends at its delimiter, and a shift is no heredoc.
            "cat > notes.txt <<'EOF'\nsome notes\nEOF\nrm src/run/CONCEPT.md\n",
            "echo $((1<<2))\nrm src/run/CONCEPT.md\n",
        ],
    );
    silent(
        &project,
        &[
            "cargo build > target/build.log 2>&1",
            "echo x > src/run/CONCEPT.proposed.md",
            "rm src/run/CONCEPT.proposed.md",
            "sed -i 's/a/b/' README.md",
            "git checkout main",
            "git restore src/run/mod.rs",
            "git -c core.hooksPath=/x/.four-loops/hooks checkout main",
            "cat > src/run/CONCEPT.proposed.md <<'EOF'\nrm src/run/CONCEPT.md\necho x > src/run/CONCEPT.md\nEOF\n",
            "cat > notes.txt <<-EOF\n\trm src/run/CONCEPT.md\n\tEOF\n",
            // No variable has such a name: this runs a command called `a-b=1`.
            "a-b=1 rm src/run/CONCEPT.md",
        ],
    );
}

/// A whole path tells its place, whatever folder the command runs in.
#[test]
fn a_whole_path_counts_by_its_place() {
    let project = project();
    let root = project.root().display();
    let owners = ["src/run/CONCEPT.md", "src/../src/new/CONCEPT.als", ".four-loops", ".four-loops/accepted/run.toml"];
    for file in owners {
        refuses_writing(&project, &[&format!("rm -f '{root}/{file}'"), &format!("cd / && echo x > '{root}/{file}'")]);
    }
    // But for a path that the shell completes, whose place is not known.
    for path in ["*/run/CONCEPT.md", "src/{run,new}/CONCEPT.md", "src/$concept/CONCEPT.md"] {
        refuses_writing(&project, &[&format!("rm {root}/{path}")]);
    }
    let elsewhere = tempfile::tempdir().unwrap();
    let elsewhere = elsewhere.path().display();
    silent(
        &project,
        &[
            &format!("cp src/run/CONCEPT.md {elsewhere}/CONCEPT.md"),
            &format!("git show HEAD:src/run/CONCEPT.md > {elsewhere}/CONCEPT.md"),
            &format!("rm -r {elsewhere}/.four-loops"),
            &format!("rm '{root}/docs/CONCEPT.md'"),
            &format!("rm '{root}/src/run/CONCEPT.proposed.md'"),
        ],
    );
}

/// The case met on 24 December 2026: an agent wanted the questions in a clone, to try something there, and was told of
/// entries. A clone is a project as another is: what it keeps comes by git, not by hand.
#[test]
fn a_question_is_copied_into_a_clone_by_git_alone() {
    let project = project();
    project.write(".four-loops/questions/one-shelf.toml", common::QUESTION);
    project.commit("Ask");
    let elsewhere = tempfile::tempdir().unwrap();
    let clone = elsewhere.path().join("clone").display().to_string();
    project.git(&["clone", "-q", ".", &clone]);
    refuses_writing(&project, &[&format!("cp .four-loops/questions/one-shelf.toml '{clone}/.four-loops/questions/'")]);
    assert!(elsewhere.path().join("clone/.four-loops/questions/one-shelf.toml").exists(), "git brought it");
}

#[test]
fn the_owners_commands_are_refused() {
    let project = project();
    for command in [
        "four-loops accept",
        "four-loops accept run",
        "four-loops decline run",
        "echo yes | four-loops accept run",
        "cargo test && four-loops accept run",
        "\"four-loops\" 'accept' run",
        "./target/debug/four-loops accept",
        "RUST_LOG=debug four-loops decline run",
        "four-loops journal mark 3 right",
        "cd src && four-loops journal mark 3 wrong 'It is the server'",
    ] {
        let reason = refused(&project, &bash(&project, command));
        let verbs = ["accept", "decline", "journal mark"];
        let verb = verbs.into_iter().find(|verb| command.replace(['\'', '"'], "").contains(verb)).unwrap();
        assert!(reason.contains("owner") && reason.contains(&format!("`four-loops {verb}`")), "{command}: {reason}");
    }
    silent(
        &project,
        &[
            "four-loops check",
            "four-loops question ask accept < case.toml",
            "four-loops ask accept",
            "four-loops keep mark 'It is the word of the owner.'",
            "four-loops journal",
            "four-loops journal && echo mark",
            "echo four-loops accept",
            "git commit -m 'four-loops accept'",
        ],
    );
}

#[test]
fn reading_an_entry_is_silent() {
    silent(
        &project(),
        &[
            "cat src/run/CONCEPT.md",
            "cat < src/run/CONCEPT.md",
            "grep -rn outcome src/run/CONCEPT.md .four-loops",
            "sed 's/a/b/' src/run/CONCEPT.md",
            "sed -e 's/i/j/' src/run/CONCEPT.md",
            "cp src/run/CONCEPT.md src/run/CONCEPT.proposed.md",
            "ln -s src/run/CONCEPT.md draft.md",
            "git log -- src/run/CONCEPT.md",
            "git log --grep restore -- src/run/CONCEPT.md",
            "git restore --staged src/run/CONCEPT.md",
            "perl -ne 'print if /i/' src/run/CONCEPT.md",
            "perl -MList::Util=sum -lane 'print' src/run/CONCEPT.md",
            "git add .four-loops src/run/CONCEPT.md && git diff --cached -- .four-loops",
            "echo \"rm src/run/CONCEPT.md\"",
            "echo done # > src/run/CONCEPT.md",
            "echo done # and not echo x > src/run/CONCEPT.md",
        ],
    );
}

/// An `AGENTS.md` with a page of these words between the marks, and with text around them.
fn agents(page: &str) -> String {
    format!(
        "# Working here\n\nThe line `<!-- four-loops:page` opens the page.\n\n<!-- four-loops:page: written by \
         `four-loops page` -->\n{page}\n<!-- /four-loops:page -->\n\nAfter the page.\n"
    )
}

#[test]
fn a_session_starts_in_silence() {
    let project = project();
    project.write("AGENTS.md", &agents("## The words of this project"));
    for source in ["startup", "resume", "compact"] {
        assert_eq!(project.hook(&project.event("SessionStart", json!({ "source": source }))), None);
    }
}

#[test]
fn explore_and_plan_get_the_page() {
    let project = project();
    let starts = |kind: &str| project.event("SubagentStart", json!({ "agent_type": kind }));
    std::fs::remove_file(project.root().join("AGENTS.md")).unwrap();
    assert_eq!(project.hook(&starts("Explore")), None, "no AGENTS.md");
    project.write("AGENTS.md", "# Working here\n\n<!-- four-loops:page: a page without its end -->\n");
    assert_eq!(project.hook(&starts("Explore")), None, "no page");

    let page = "## The words of this project\n\n- **Run** (`src/run/`): carry out a piece of work.";
    project.write("AGENTS.md", &agents(page));
    for kind in ["Explore", "Plan"] {
        let context = told(&project, &starts(kind));
        assert!(context.ends_with(page), "the page as it stands, and nothing after it: {context}");
        assert!(!context.contains("Working here"), "nothing before it: {context}");
    }
    for kind in ["general-purpose", "cold-reader", ""] {
        assert_eq!(project.hook(&starts(kind)), None, "{kind}");
    }

    // Counted in characters, not in bytes; one more, and the page is only named.
    let longest = "é".repeat(9_900);
    project.write("AGENTS.md", &agents(&longest));
    let context = told(&project, &starts("Plan"));
    assert!(context.contains(&longest) && context.chars().count() <= 10_000);
    project.write("AGENTS.md", &agents(&format!("{longest}e")));
    let context = told(&project, &starts("Plan"));
    assert!(!context.contains("éé") && context.contains(&*project.root().join("AGENTS.md").to_string_lossy()));
}

#[test]
fn explore_gets_the_page_of_the_file_that_the_settings_name() {
    let project = project();
    let page = "## The words of this project\n\n- **Run** (`src/run/`): carry out a piece of work.";
    project.write("AGENTS.md", &agents("Another page."));
    project.write("CLAUDE.local.md", &agents(page));
    let settings = project.read("four-loops.toml");
    project.write("four-loops.toml", &format!("page = \"CLAUDE.local.md\"\n{settings}"));
    let explore = project.event("SubagentStart", json!({ "agent_type": "Explore" }));
    let context = told(&project, &explore);
    assert!(context.contains("the page of its CLAUDE.local.md") && context.ends_with(page), "{context}");
    // The check tells of settings that do not read, and the page of AGENTS.md is better than none.
    project.write("four-loops.toml", "page = ");
    assert!(told(&project, &explore).ends_with("Another page."));
}

#[test]
fn an_unknown_event_or_a_broken_input_never_gives_status_2() {
    let project = project();
    for name in ["PostToolUse", "Stop", "SomethingNew"] {
        assert_eq!(project.hook(&project.event(name, json!({ "tool_name": "Edit" }))), None, "{name}");
    }
    let odd = [
        project.call("Read", json!({ "file_path": project.root().join("src/run/CONCEPT.md") })),
        project.call("SomethingNew", json!({ "file_path": project.root().join("src/run/CONCEPT.md") })),
        project.call("Edit", json!({})),
        project.call("Bash", json!({ "command": 3 })),
        json!({}),
        json!([]),
        json!("PreToolUse"),
    ];
    for input in &odd {
        assert_eq!(project.hook(input), None, "{input}");
    }
    for (arguments, input) in [
        (vec!["hook", "claude"], ""),
        (vec!["hook", "claude"], "{ \"hook_event_name\": "),
        (vec!["hook", "claude", "--later"], "{}"),
        (vec!["hook", "another-agent"], "{}"),
        (vec!["hook"], "{}"),
    ] {
        let run = project.run(&arguments, input);
        assert_eq!((run.code(), run.stdout()), (1, String::new()), "{arguments:?}");
        assert!(run.stderr().starts_with("error: "), "{arguments:?}: {}", run.stderr());
    }
    // Another command keeps its own status for arguments that do not read.
    assert_eq!(project.run(&["check", "--later"], "").code(), 2);
}

#[test]
fn settings_that_do_not_read_let_the_edit_through() {
    let project = project();
    for (settings, problem) in [
        ("concepts = \"src\"\nsyncs = \"src/syncs\"\nshared = \"src/shared\"\nstrict = true\n", "strict"),
        ("concepts = \"src\n", "four-loops.toml"),
        ("concepts = \"../elsewhere\"\nsyncs = \"src/syncs\"\nshared = \"src/shared\"\n", "../elsewhere"),
    ] {
        project.write("four-loops.toml", settings);
        let inputs = [&edits(&project, "src/run/CONCEPT.md")[0], &edits(&project, "four-loops.toml")[0]];
        for input in inputs.into_iter().chain([&bash(&project, "rm src/run/CONCEPT.md")]) {
            let context = told(&project, input);
            assert!(context.contains("four-loops.toml") && context.contains(problem), "{context}");
            assert_eq!(context.lines().count(), 1, "{context}");
        }
        assert_eq!(project.hook(&project.edited("Write", "src/run/job.py", "")), None, "it is told once");
    }
}
