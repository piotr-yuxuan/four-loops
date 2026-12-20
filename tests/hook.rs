//! The edit hook as Claude Code runs it: `four-loops hook claude` reads one JSON object on
//! standard input, as Claude Code documents a PreToolUse call, and answers with one JSON
//! object on standard output, or nothing, always with exit status 0. A refusal denies the
//! call with a reason; context comes without a permission decision. The store is made and
//! recorded by four-loops itself; the hook never runs Alloy, so it needs no specification.

mod common;

use common::Project;
use serde_json::{Value, json};

/// Relation's English entry, which rejects `node` bare and `source` in one sense.
const RELATION: &str = "+++\n\
    concept = \"Relation\"\n\
    tier = \"kernel\"\n\
    avoid = [\"node\", \"source: for a base relation\"]\n\
    +++\n\n\
    # Relation\n\n\
    A named set of rows with named columns that SQL names.\n";

/// A ruling that retires `Holder` for `Piece`.
const RULING: &str = "id = \"R1\"\nkind = \"ruling\"\nstatus = \"accepted\"\ntitle = \"Pieces replace holders\"\n\
    retires = [{ name = \"Holder\", replaced_by = \"Piece\" }]\n";

/// The files of the word checks; Relation's home, its operations, and the file that it claims.
const CODE: &str = "[words]\npaths = [\"notes/**\"]\n\n[concept.Relation]\nhome = [\"Relation\"]\n\
    operations = [\"Relation::read: reads one relation\", \"relations_of: lists the relations of a query\"]\n\
    paths = [\"src/relation.rs\"]\n";

const SOURCE: &str = "pub struct Relation;\n\n\
    impl Relation {\n    pub fn read() -> Self {\n        Relation\n    }\n}\n\n\
    pub fn relations_of() {}\n";

/// A version of `src/relation.rs` written before the rules: a homeless struct, a function with
/// a retired name and one with a word that Relation rejects.
const LEGACY: &str = "pub struct Relation;\n\npub struct Stray;\n\n\
    pub fn holder_count() -> usize {\n    0\n}\n\n\
    pub fn node_count() -> usize {\n    0\n}\n";

/// A project whose store four-loops made and recorded, its rules about names refusing, with
/// `src/relation.rs`, which Relation claims, and `src/other.rs`, which no concept claims.
fn project() -> Project {
    let project = Project::new();
    project.ok(&["init", "--locale", "en-GB"]);
    project.write(".concepts/four-loops.toml", common::REFUSING);
    project.write(".concepts/relation.en-GB.md", RELATION);
    project.write(".concepts/decisions/R1.toml", RULING);
    project.write(".concepts/code.toml", CODE);
    // A ruling that the owner took before four-loops is committed, then adopted.
    project.commit("Write the store");
    project.ok(&["adopt"]);
    project.write("src/relation.rs", SOURCE);
    project.write("src/other.rs", "pub fn other() {}\n");
    project
}

/// The input of a PreToolUse call of a tool, as Claude Code documents it.
fn call(project: &Project, tool: &str, tool_input: Value) -> Value {
    json!({
        "session_id": "hook-tests",
        "transcript_path": project.root().join(".home/transcript.jsonl"),
        "cwd": project.root(),
        "permission_mode": "default",
        "hook_event_name": "PreToolUse",
        "tool_name": tool,
        "tool_input": tool_input,
    })
}

fn edit(project: &Project, path: &str, old: &str, new: &str) -> Value {
    let file = project.root().join(path);
    call(project, "Edit", json!({ "file_path": file, "old_string": old, "new_string": new, "replace_all": false }))
}

fn write(project: &Project, path: &str, content: &str) -> Value {
    call(project, "Write", json!({ "file_path": project.root().join(path), "content": content }))
}

fn bash(project: &Project, command: &str) -> Value {
    call(project, "Bash", json!({ "command": command, "description": "Runs a command" }))
}

/// An edit of the file at `path` that adds `item` after `last`, the text at the file's end.
fn add(project: &Project, path: &str, last: &str, item: &str) -> Value {
    edit(project, path, last, &format!("{last}\n{item}"))
}

/// The hook's answer to an input: None when it says nothing.
fn answer(project: &Project, input: &Value) -> Option<Value> {
    let run = project.run(&["hook", "claude"], &input.to_string());
    assert_eq!(run.code(), 0, "{}", run.stderr());
    let stdout = run.stdout();
    (!stdout.trim().is_empty()).then(|| serde_json::from_str(&stdout).expect("one JSON object"))
}

/// The reason of an answer that denies the call.
#[track_caller]
fn denied(answer: Option<Value>) -> String {
    let answer = answer.expect("a refusal, not silence");
    let output = &answer["hookSpecificOutput"];
    assert_eq!(output["hookEventName"], "PreToolUse", "{answer}");
    assert_eq!(output["permissionDecision"], "deny", "{answer}");
    output["permissionDecisionReason"].as_str().expect("a reason").to_owned()
}

/// The context of an answer that adds context, which makes no permission decision.
#[track_caller]
fn informed(answer: Option<Value>) -> String {
    let answer = answer.expect("context, not silence");
    let output = &answer["hookSpecificOutput"];
    assert_eq!(output["hookEventName"], "PreToolUse", "{answer}");
    assert_eq!(output.get("permissionDecision"), None, "{answer}");
    output["additionalContext"].as_str().expect("a context").to_owned()
}

/// Asserts that the hook refuses each command as one that writes into the store.
#[track_caller]
fn refuses_writing(project: &Project, commands: &[&str]) {
    for command in commands {
        let reason = denied(answer(project, &bash(project, command)));
        assert!(reason.contains("`.concepts/`") && reason.contains("four-loops write"), "{command}: {reason}");
    }
}

/// Asserts that the hook says nothing of each command.
#[track_caller]
fn passes(project: &Project, commands: &[&str]) {
    for command in commands {
        assert_eq!(answer(project, &bash(project, command)), None, "{command}");
    }
}

#[test]
fn an_edit_of_the_store_is_refused_naming_the_copy_route() {
    let project = project();
    let edits = [
        (write(&project, ".concepts/relation.en-GB.md", "+++\n"), "relation.en-GB.md"),
        (edit(&project, ".concepts/code.toml", "Relation", "Piece"), "code.toml"),
    ];
    for (input, path) in edits {
        let reason = denied(answer(&project, &input));
        let command = format!("`four-loops write {path} < copy`");
        let route = ["byte for byte", "out of `.concepts/`", "edit the copy", command.as_str()];
        assert!(route.iter().all(|step| reason.contains(step)), "{reason}");
    }
    // The route itself passes the hook.
    passes(&project, &["cp .concepts/code.toml copy", "four-loops write code.toml < copy"]);
}

/// A frozen store's refusal names no command that the store would refuse in turn.
#[test]
fn an_edit_of_a_frozen_store_is_told_what_the_store_still_records() {
    let project = project();
    project.ok(&["freeze"]);
    let reason = denied(answer(&project, &write(&project, ".concepts/relation.en-GB.md", "+++\n")));
    assert!(reason.contains("the store is frozen") && reason.contains("four-loops difference new"), "{reason}");
    assert!(!reason.contains("four-loops write"), "{reason}");
    let reason = denied(answer(&project, &edit(&project, ".concepts/code.toml", "Relation", "Piece")));
    assert!(reason.contains("`four-loops write code.toml < copy`"), "{reason}");
}

#[test]
fn an_item_named_with_a_retired_name_is_refused() {
    let project = project();
    let reason =
        denied(answer(&project, &add(&project, "src/other.rs", "pub fn other() {}\n", "pub fn holder_count() {}\n")));
    assert!(reason.contains("holder_count") && reason.contains("R1") && reason.contains("Piece"), "{reason}");
}

#[test]
fn a_type_that_no_home_claims_is_refused() {
    let project = project();
    let reason = denied(answer(&project, &write(&project, "src/stray.rs", "pub struct Stray;\n")));
    assert!(reason.contains("Stray") && reason.contains("four-loops home add"), "{reason}");
}

#[test]
fn a_rejected_word_is_refused_in_a_file_that_its_concept_claims() {
    let project = project();
    let input = add(&project, "src/relation.rs", "pub fn relations_of() {}\n", "pub fn node_count() {}\n");
    let reason = denied(answer(&project, &input));
    assert!(reason.contains("node_count") && reason.contains("Relation"), "{reason}");
}

#[test]
fn a_rule_that_the_settings_do_not_raise_advises_in_the_same_words() {
    let project = project();
    let edits = [
        add(&project, "src/other.rs", "pub fn other() {}\n", "pub fn holder_count() {}\n"),
        add(&project, "src/other.rs", "pub fn other() {}\n", "pub struct Stray;\n"),
        add(&project, "src/relation.rs", "pub fn relations_of() {}\n", "pub fn node_count() {}\n"),
        write(&project, "notes/plan.md", "The Holder keeps it.\n"),
    ];
    let refusals: Vec<String> = edits.iter().map(|edit| denied(answer(&project, edit))).collect();
    let refuse = |rules: &str| {
        project.write(".concepts/four-loops.toml", &format!("locale = \"en-GB\"\n\n[rules]\nrefuse = [{rules}]\n"));
        project.ok(&["adopt"]);
    };
    refuse("");
    for (edit, refusal) in edits.iter().zip(&refusals) {
        let advice = informed(answer(&project, edit));
        assert!(
            refusal.lines().all(|line| advice.contains(line.trim_start_matches("four-loops: "))),
            "{refusal}\n{advice}"
        );
    }
    denied(answer(&project, &write(&project, ".concepts/code.toml", "")));
    refuse("\"retired\"");
    denied(answer(&project, &edits[0]));
    denied(answer(&project, &edits[3]));
    informed(answer(&project, &edits[1]));
    informed(answer(&project, &edits[2]));
}

#[test]
fn a_rejected_word_advises_in_a_file_that_its_concept_does_not_claim() {
    let project = project();
    let context =
        informed(answer(&project, &add(&project, "src/other.rs", "pub fn other() {}\n", "pub fn node_count() {}\n")));
    assert!(context.contains("node_count") && context.contains("Relation"), "{context}");
}

#[test]
fn every_kind_of_item_is_judged() {
    let project = project();
    let homeless = [
        "pub enum Stray {\n    A,\n}\n",
        "pub trait Stray {}\n",
        "pub type Stray = u8;\n",
        "pub union Stray {\n    a: u8,\n}\n",
    ];
    for item in homeless {
        let reason = denied(answer(&project, &add(&project, "src/other.rs", "pub fn other() {}\n", item)));
        assert!(reason.contains("`Stray`") && reason.contains("four-loops home add"), "{item}: {reason}");
        // A new concept is proposed, which either state of the store takes.
        assert!(reason.contains("four-loops decision new --id"), "{item}: {reason}");
    }
    let retired = [
        ("pub const HOLDER_LIMIT: usize = 1;\n", "HOLDER_LIMIT"),
        ("pub static HOLDER_NAME: &str = \"x\";\n", "HOLDER_NAME"),
        ("pub mod holders {}\n", "holders"),
        ("macro_rules! holder {\n    () => {};\n}\n", "holder"),
    ];
    for (item, name) in retired {
        let reason = denied(answer(&project, &add(&project, "src/other.rs", "pub fn other() {}\n", item)));
        assert!(reason.contains(&format!("`{name}`")) && reason.contains("Piece"), "{item}: {reason}");
    }
}

#[test]
fn a_retired_name_written_into_a_file_of_the_word_checks_is_refused() {
    let project = project();
    let input = write(&project, "notes/design.md", "# Design\n\nEach Holder keeps a row.\n");
    let reason = denied(answer(&project, &input));
    assert!(reason.contains("`Holder`") && reason.contains("R1") && reason.contains("Piece"), "{reason}");
}

#[test]
fn a_retired_name_that_a_text_holds_already_is_refused_when_its_uses_grow() {
    let project = project();
    project.write("notes/design.md", "# Design\n\nEach Holder keeps a row.\n");
    // A line that holds it, changed or moved, is no new use.
    let changed = edit(&project, "notes/design.md", "Each Holder keeps a row.", "Each Holder keeps one row.");
    assert_eq!(answer(&project, &changed), None);
    let moved = edit(
        &project,
        "notes/design.md",
        "# Design\n\nEach Holder keeps a row.\n",
        "Each Holder keeps a row.\n\n# Design\n",
    );
    assert_eq!(answer(&project, &moved), None);
    let more = add(&project, "notes/design.md", "Each Holder keeps a row.\n", &"A Holder is a piece.\n".repeat(5));
    let reason = denied(answer(&project, &more));
    assert!(reason.contains("`Holder`") && reason.contains("Piece"), "{reason}");
    assert_eq!(reason.matches("notes/design.md:").count(), 5, "only the new uses: {reason}");
}

#[test]
fn a_retired_name_in_text_is_refused_at_the_line_that_brings_it() {
    let project = project();
    project.write("notes/design.md", "# Design\n\nEach Holder keeps a row.\n\nThe end.\n");
    // The line that held it already is left unchanged, where it was or moved down, while one
    // call brings the name above it, or above and below it.
    let written = "A Holder is a piece.\n\n# Design\n\nEach Holder keeps a row.\n\nThe end.\n";
    let edits = json!([
        { "old_string": "# Design", "new_string": "# Holder design" },
        { "old_string": "The end.", "new_string": "The end, says a Holder." },
    ]);
    let multi = json!({ "file_path": project.root().join("notes/design.md"), "edits": edits });
    let cases = [
        (edit(&project, "notes/design.md", "# Design", "# Holder design"), vec![1]),
        (write(&project, "notes/design.md", written), vec![1]),
        (call(&project, "MultiEdit", multi), vec![1, 5]),
    ];
    for (input, lines) in cases {
        let reason = denied(answer(&project, &input));
        assert!(lines.iter().all(|line| reason.contains(&format!("notes/design.md:{line}: `Holder`"))), "{reason}");
        assert_eq!(reason.matches("notes/design.md:").count(), lines.len(), "only the new uses: {reason}");
    }
}

#[test]
fn test_code_and_members_of_trait_implementations_are_silent() {
    let project = project();
    let tests = "#[cfg(test)]\nmod tests {\n    struct Holder;\n\n    #[test]\n    fn node() {}\n}\n";
    assert_eq!(answer(&project, &add(&project, "src/other.rs", "pub fn other() {}\n", tests)), None);
    let members = "impl Visit for Relation {\n    type Node = u8;\n\n    fn visit_node(&self) {}\n}\n";
    assert_eq!(answer(&project, &add(&project, "src/relation.rs", "pub fn relations_of() {}\n", members)), None);
}

#[test]
fn the_functions_that_a_trait_declares_are_judged() {
    let project = project();
    let declared =
        "pub trait Walk {\n    fn node_list(&self);\n\n    fn holder_count(&self) -> usize {\n        0\n    }\n}\n";
    let input = add(&project, "src/relation.rs", "pub fn relations_of() {}\n", declared);
    let reason = denied(answer(&project, &input));
    assert!(reason.contains("`node_list`") && reason.contains("`holder_count`"), "{reason}");
}

#[test]
fn an_item_added_to_a_claimed_file_brings_its_concepts_meaning_and_operations() {
    let project = project();
    let input = add(&project, "src/relation.rs", "pub fn relations_of() {}\n", "pub fn width() -> usize {\n    0\n}\n");
    let context = informed(answer(&project, &input));
    assert!(context.contains("Relation"), "{context}");
    assert!(context.contains("A named set of rows with named columns that SQL names."), "{context}");
    assert!(context.contains("Relation::read: reads one relation"), "{context}");
    assert!(context.contains("relations_of: lists the relations of a query"), "{context}");
}

#[test]
fn advice_joins_the_steering_context() {
    let project = project();
    let input = add(&project, "src/relation.rs", "pub fn relations_of() {}\n", "pub fn source_rows() {}\n");
    let context = informed(answer(&project, &input));
    assert!(context.contains("A named set of rows") && context.contains("Relation::read"), "{context}");
    let advice = "which Relation rejects (for a base relation): keep it only if";
    assert!(context.contains("source_rows") && context.contains(advice), "{context}");
}

#[test]
fn an_edit_that_adds_no_item_or_breaks_no_rule_is_silent() {
    let project = project();
    assert_eq!(answer(&project, &edit(&project, "src/relation.rs", "        Relation\n", "        Self\n")), None);
    assert_eq!(answer(&project, &add(&project, "src/other.rs", "pub fn other() {}\n", "pub fn width() {}\n")), None);
    assert_eq!(answer(&project, &write(&project, "notes.txt", "Holder, node\n")), None);
}

#[test]
fn an_edit_of_a_file_that_breaks_the_rules_already_is_judged_by_what_it_adds() {
    let project = project();
    project.write("src/relation.rs", LEGACY);
    // A line changed inside a body, and a declaration moved within the file, add no item.
    let body =
        edit(&project, "src/relation.rs", "holder_count() -> usize {\n    0", "holder_count() -> usize {\n    1");
    assert_eq!(answer(&project, &body), None);
    let block = "pub struct Stray;\n\npub fn holder_count() -> usize {\n    0\n}\n";
    let moved = "pub fn holder_count() -> usize {\n    0\n}\n\npub struct Stray;\n";
    assert_eq!(answer(&project, &edit(&project, "src/relation.rs", block, moved)), None);
    // A second item of each name is new.
    let again = "mod more {\n    pub struct Stray;\n\n    pub fn holder_count() {}\n\n    pub fn node_count() {}\n}\n";
    let input = add(&project, "src/relation.rs", "pub fn node_count() -> usize {\n    0\n}\n", again);
    let reason = denied(answer(&project, &input));
    assert!(["`Stray`", "`holder_count`", "`node_count`"].iter().all(|name| reason.contains(name)), "{reason}");
}

#[test]
fn every_edit_of_a_multi_edit_counts() {
    let project = project();
    let edits = json!([
        { "old_string": "pub fn other() {}", "new_string": "pub fn other() {}\npub fn width() {}" },
        { "old_string": "pub fn width() {}", "new_string": "pub fn width() {}\npub fn holders() {}", "replace_all": false },
    ]);
    let input =
        call(&project, "MultiEdit", json!({ "file_path": project.root().join("src/other.rs"), "edits": edits }));
    let reason = denied(answer(&project, &input));
    assert!(reason.contains("holders"), "{reason}");
}

#[test]
fn a_post_tool_use_call_is_silent() {
    let project = project();
    let refused = add(&project, "src/other.rs", "pub fn other() {}\n", "pub fn holder_count() {}\n");
    let steered = add(&project, "src/relation.rs", "pub fn relations_of() {}\n", "pub fn width() {}\n");
    for mut input in [refused, steered] {
        input["hook_event_name"] = json!("PostToolUse");
        input["tool_response"] = json!({ "filePath": input["tool_input"]["file_path"], "success": true });
        assert_eq!(answer(&project, &input), None, "{input}");
    }
}

#[test]
fn a_command_that_redirects_its_output_into_the_store_is_refused() {
    let project = project();
    refuses_writing(
        &project,
        &[
            "echo x > .concepts/relation.en-GB.md",
            "echo x >> .concepts/relation.en-GB.md",
            "ls 1> .concepts/listing.txt",
            "cargo build 2> .concepts/build.log",
            "cargo build &> .concepts/build.log",
            "echo x >.concepts/relation.en-GB.md",
            "echo x 2>>.concepts/build.log",
            "echo x > '.concepts/relation.en-GB.md'",
        ],
    );
    passes(&project, &["cargo build 2>&1", "cargo build > target/build.log 2>&1", "echo 'x > .concepts/code.toml'"]);
}

#[test]
fn tee_rm_touch_and_truncate_on_the_store_are_refused() {
    let project = project();
    refuses_writing(
        &project,
        &[
            "echo x | tee .concepts/relation.en-GB.md",
            "echo x | tee -a notes.txt .concepts/relation.en-GB.md",
            "rm -f .concepts/relation.en-GB.md",
            "rm -rf .concepts",
            "touch .concepts/table.en-GB.md",
            "truncate -s 0 .concepts/code.toml",
        ],
    );
    passes(&project, &["echo x | tee notes.txt", "rm -rf target", "touch src/new.rs"]);
}

#[test]
fn a_copy_move_installation_or_link_into_the_store_is_refused() {
    let project = project();
    refuses_writing(
        &project,
        &[
            "cp draft.md .concepts/relation.en-GB.md",
            "mv draft.md .concepts/",
            "install -m 644 draft.md .concepts/relation.en-GB.md",
            "ln -s ../draft.md .concepts/relation.en-GB.md",
            // A redirection's descriptor is not an operand.
            "cp draft.md .concepts/relation.en-GB.md 2>/dev/null",
        ],
    );
    passes(&project, &["cp .concepts/relation.en-GB.md draft.md", "ln -s .concepts/relation.en-GB.md draft.md"]);
}

#[test]
fn sed_in_place_on_the_store_is_refused() {
    let project = project();
    refuses_writing(
        &project,
        &[
            "sed -i 's/node/vertex/' .concepts/relation.en-GB.md",
            "sed -i.bak -e 's/node/vertex/' .concepts/relation.en-GB.md",
            "sed -Ei 's/node/vertex/' .concepts/relation.en-GB.md",
            "sed --in-place 's/node/vertex/' .concepts/code.toml",
        ],
    );
    passes(
        &project,
        &[
            "sed 's/node/vertex/' .concepts/relation.en-GB.md",
            "sed -e 's/i/j/' .concepts/code.toml",
            "sed -i 's/node/vertex/' README.md",
        ],
    );
}

#[test]
fn git_checkout_or_restore_of_the_store_is_refused() {
    let project = project();
    refuses_writing(
        &project,
        &[
            "git checkout -- .concepts/relation.en-GB.md",
            "git checkout HEAD~1 .concepts",
            "git restore .concepts/code.toml",
            "git -C . restore --source=HEAD~1 .concepts/relation.en-GB.md",
            "git -c core.quotePath=false restore .concepts/code.toml",
            "git --git-dir .git --work-tree . checkout -- .concepts/code.toml",
            // Run from inside the store, a pathspec need not name it.
            "git -C .concepts checkout README.md",
            "git -C .concepts restore .",
            "git --work-tree=.concepts checkout README.md",
        ],
    );
    passes(
        &project,
        &[
            "git checkout main",
            "git restore src/relation.rs",
            "git log -- .concepts",
            // The subcommand is `log`: `restore` and `checkout` are what it searches for.
            "git log --grep restore -- .concepts/",
            "git log --grep checkout -- .concepts/",
            // A value of `-c` is a setting, not a path.
            "git -c core.hooksPath=/x/.concepts/hooks checkout main",
        ],
    );
}

#[test]
fn the_commands_that_only_the_owner_runs_are_refused() {
    let project = project();
    for command in [
        "four-loops open",
        "four-loops ack D1",
        "four-loops decision accept R2",
        "four-loops --root . decision --root . accept R2",
        "echo Yes | four-loops decision accept R2",
        "four-loops sweep --write-baseline",
        "./target/debug/four-loops open",
        "four-loops --root . open",
        "RUST_LOG=debug four-loops open",
    ] {
        let reason = denied(answer(&project, &bash(&project, command)));
        assert!(reason.contains("owner"), "{command}: {reason}");
    }
    passes(
        &project,
        &[
            "four-loops check",
            "four-loops sweep",
            "four-loops sweep --prune",
            "four-loops decision new --id Q1 --title open --kind open-question",
            "four-loops decision new --id R2 --title accept",
            "four-loops decision settle R2",
            "git add .concepts/decisions/Q1.toml && git commit -q -m 'Record Q1'",
            "git diff -- .concepts",
        ],
    );
}

#[test]
fn a_heredoc_body_is_left_out() {
    let project = project();
    passes(
        &project,
        &[
            "four-loops write .concepts/k.als <<'EOF'\nsig A { f: A -> A }\nfact { all a: A | a.f => a }\npred p { #A > 1 }\nEOF\n",
            "four-loops write .concepts/k.als <<EOF\nfact { all a: A | a.f => a }\nEOF",
            "four-loops write .concepts/k.als <<\"EOF\"\nsig B { g: B -> B }\nEOF",
            "four-loops write .concepts/k.als <<-EOF\n\tpred q { #B > 2 }\n\tEOF\n",
            "cat > notes.txt <<'EOF'\nrm .concepts/relation.en-GB.md\necho x > .concepts/code.toml\nEOF\n",
        ],
    );
    // The body ends at its delimiter: what follows is read again.
    refuses_writing(&project, &["cat > notes.txt <<'EOF'\nsome notes\nEOF\nrm .concepts/relation.en-GB.md\n"]);
    // A shift is no heredoc: no line is its delimiter, and the lines after it are read.
    refuses_writing(
        &project,
        &["echo $((1<<2))\nrm .concepts/relation.en-GB.md\n", "(( n <<= 1 ))\nrm .concepts/relation.en-GB.md\n"],
    );
}

#[test]
fn every_simple_command_of_a_line_is_read() {
    let project = project();
    refuses_writing(
        &project,
        &[
            "cargo test && rm .concepts/relation.en-GB.md",
            "cargo test || rm .concepts/relation.en-GB.md",
            "cd src; rm ../.concepts/relation.en-GB.md",
            "cargo test\nrm .concepts/relation.en-GB.md",
            "cargo test | tee .concepts/test.log",
            "sleep 1 & rm .concepts/relation.en-GB.md",
            "if true; then rm .concepts/relation.en-GB.md; fi",
        ],
    );
}

#[test]
fn reading_the_store_is_silent() {
    let project = project();
    passes(
        &project,
        &[
            "cat .concepts/relation.en-GB.md",
            "grep -rn node .concepts",
            "ls -la .concepts/en",
            "echo \"rm .concepts/relation.en-GB.md\"",
            "echo done # > .concepts/relation.en-GB.md",
        ],
    );
}

#[test]
fn a_store_that_does_not_read_refuses_only_edits_of_the_store() {
    let project = project();
    project.write(".concepts/code.toml", "[concept.Relation\n");
    let reason = denied(answer(&project, &write(&project, ".concepts/code.toml", CODE)));
    assert!(reason.contains("does not read") && reason.contains("four-loops"), "{reason}");
    let input = add(&project, "src/relation.rs", "pub fn relations_of() {}\n", "pub fn node_count() {}\n");
    let context = informed(answer(&project, &input));
    assert!(context.contains("the concept store does not read") && context.contains("four-loops check"), "{context}");
    assert_eq!(answer(&project, &write(&project, "notes.txt", "Holder, node\n")), None);
    passes(&project, &["rm .concepts/relation.en-GB.md", "four-loops open", "git checkout -- .concepts/code.toml"]);
}

/// The sweep applies the same rules to the whole tree; a type defined in several files is
/// reported at its second place, the places in path order, whatever order the files are
/// listed in.
#[test]
fn the_sweep_names_the_places_of_a_type_defined_twice_in_path_order() {
    let project = project();
    for name in ["c", "a", "e", "b", "d"] {
        project.write(&format!("src/{name}.rs"), "pub struct Row;\n");
    }
    let output = project.run(&["sweep"], "").stdout();
    let places = ["src/a.rs:1", "src/b.rs:1", "src/c.rs:1", "src/d.rs:1", "src/e.rs:1"];
    let line = (output.lines())
        .find(|line| places.iter().all(|place| line.contains(place)))
        .unwrap_or_else(|| panic!("no line names every place:\n{output}"));
    assert!(line.starts_with("error: src/b.rs:1: "), "{output}");
    assert!(line.contains(&places.join(", ")), "{output}");
}

/// An avoided word may be a table; one that allows the word in the files of a concept that no
/// entry translates is reported by the store's check, since it would never match.
#[test]
fn an_allow_that_names_no_concept_is_reported() {
    let project = project();
    let entry = RELATION.replace(
        "avoid = [\"node\", \"source: for a base relation\"]",
        "avoid = [\"node\", { word = \"output\", allow = [\"Nowhere\"] }]",
    );
    project.write(".concepts/relation.en-GB.md", &entry);
    project.ok(&["adopt"]);
    let run = project.run(&["check"], "");
    assert_ne!(run.code(), 0, "{}", run.stdout());
    assert!(
        run.stdout()
            .lines()
            .any(|line| line.starts_with("error:") && line.contains("`output`") && line.contains("Nowhere")),
        "{}",
        run.stdout()
    );
}

/// Relation's entry with `node` written as a table, in place of the bare word.
fn with_node(project: &Project, table: &str) {
    let entry = RELATION.replace("avoid = [\"node\",", &format!("avoid = [{table},"));
    project.write(".concepts/relation.en-GB.md", &entry);
    project.ok(&["adopt"]);
}

/// Names inside an item only ever advise: a bare rejected word in a field of a file that its
/// concept claims, which at an item would refuse, advises, with the name in the concept's
/// own words.
#[test]
fn a_word_at_a_field_advises_and_never_refuses() {
    let project = project();
    let input =
        edit(&project, "src/relation.rs", "pub struct Relation;", "pub struct Relation {\n    node_count: usize,\n}");
    let context = informed(answer(&project, &input));
    assert!(context.contains("`node_count` uses `node`, which Relation rejects"), "{context}");
    assert!(context.contains("`relation_count`, which no declaration bears yet"), "{context}");
}

/// By default a rejected word is not judged in parameters and locals, where it often keeps
/// its ordinary sense; a table's `roles` judges it there.
#[test]
fn a_local_is_judged_only_where_roles_say_so() {
    let project = project();
    let body = |project: &Project| {
        edit(project, "src/relation.rs", "pub fn relations_of() {}", "pub fn relations_of() {\n    let node = 1;\n}")
    };
    assert_eq!(answer(&project, &body(&project)), None);
    with_node(&project, "{ word = \"node\", roles = [\"local\"] }");
    let context = informed(answer(&project, &body(&project)));
    assert!(context.contains("`node` uses `node`") && context.contains("`relation`"), "{context}");
}

/// A retired name refuses at an item and advises inside one, naming its ruling and the name
/// that replaces it.
#[test]
fn a_retired_name_at_a_parameter_advises() {
    let project = project();
    let input = edit(&project, "src/relation.rs", "pub fn relations_of() {}", "pub fn relations_of(holder: u8) {}");
    let context = informed(answer(&project, &input));
    assert!(context.contains("`holder` uses `Holder`, which R1 retired for `Piece`"), "{context}");
    assert!(context.contains("`piece`, which no declaration bears yet"), "{context}");
}

/// A word that its entry allows in the files of a concept is silent there, and judged as
/// before elsewhere.
#[test]
fn an_allowed_concepts_files_hear_nothing_of_the_word() {
    let project = project();
    with_node(&project, "{ word = \"node\", allow = [\"Relation\"] }");
    let here = add(&project, "src/relation.rs", "pub fn relations_of() {}\n", "pub fn node_count() {}\n");
    let context = informed(answer(&project, &here));
    assert!(!context.contains("rejects"), "only the concept's steer: {context}");
    let there = add(&project, "src/other.rs", "pub fn other() {}\n", "pub fn node_count() {}\n");
    let context = informed(answer(&project, &there));
    assert!(context.contains("`node_count` uses `node`, which Relation rejects"), "{context}");
}

/// The name in the concept's own words says whether a declaration of the tree bears it, and
/// where; the concept is shown with its entry and the place of its home's type.
#[test]
fn a_suggested_name_says_whether_it_is_free_or_borne() {
    let project = project();
    let input = add(&project, "src/other.rs", "pub fn other() {}\n", "pub fn node_count() {}\n");
    let context = informed(answer(&project, &input));
    assert!(context.contains("`relation_count`, which no declaration bears yet"), "{context}");
    assert!(context.contains("Relation (.concepts/relation.en-GB.md): A named set of rows"), "{context}");
    assert!(context.contains("Its home: `Relation` (struct) at src/relation.rs:1"), "{context}");
    // A declaration bears the name only as it is spelt: a type `RelationCount` does not.
    project.write("src/other.rs", "pub fn other() {}\n\npub struct RelationCount;\n");
    let context = informed(answer(&project, &input));
    assert!(context.contains("`relation_count`, which no declaration bears yet"), "{context}");
    project.write("src/other.rs", "pub fn other() {}\n\npub fn relation_count() {}\n");
    let context = informed(answer(&project, &input));
    // The edited file is read as the edit leaves it, with `node_count` added above.
    assert!(context.contains("`relation_count` (function) at src/other.rs:5 bears already"), "{context}");
}

/// An item whose name stands already in another file is moved or copied by the edit: a bare
/// rejected word in it advises, naming the other place, where a new name is refused.
#[test]
fn a_name_moved_from_another_file_advises_rather_than_refuses() {
    let project = project();
    project.write("src/legacy.rs", "pub fn node_count() -> usize {\n    0\n}\n");
    let moved =
        add(&project, "src/relation.rs", "pub fn relations_of() {}\n", "pub fn node_count() -> usize {\n    0\n}\n");
    let context = informed(answer(&project, &moved));
    assert!(context.contains("src/legacy.rs:1") && context.contains("moves or copies"), "{context}");
    let new = add(&project, "src/relation.rs", "pub fn relations_of() {}\n", "pub fn node_total() {}\n");
    denied(answer(&project, &new));
}

/// A type added under a name that a type of another file bears is shown that type, since a
/// home names a type by its name alone.
#[test]
fn a_type_named_elsewhere_is_named_with_its_place() {
    let project = project();
    let input = add(&project, "src/other.rs", "pub fn other() {}\n", "pub struct Relation;\n");
    let context = informed(answer(&project, &input));
    assert!(context.contains("`Relation` (struct) at src/relation.rs:1, in the home of Relation,"), "{context}");
    assert!(context.contains("defined twice"), "{context}");
}

/// A concept's own name, added in that concept's files while a type of another file bears it,
/// suggests renaming the other, after the concept or the file that holds it.
#[test]
fn a_concepts_own_name_suggests_renaming_the_bearer_elsewhere() {
    let project = project();
    project.write("src/relation.rs", "pub fn relations_of() {}\n");
    project.write("src/other.rs", "pub struct Relation;\n");
    let input = add(&project, "src/relation.rs", "pub fn relations_of() {}\n", "pub struct Relation;\n");
    let context = informed(answer(&project, &input));
    let rename = "if the type at src/other.rs:1 is no Relation, renaming it there to `OtherRelation`, which no \
                  declaration bears yet, would leave the word to its concept";
    assert!(context.contains(rename), "{context}");
}

/// Guidance comes only with something to say: a new name with no verdict, outside every
/// concept's files, and a local with an ordinary name, still get silence.
#[test]
fn an_edit_with_nothing_to_say_still_says_nothing() {
    let project = project();
    assert_eq!(answer(&project, &add(&project, "src/other.rs", "pub fn other() {}\n", "pub fn helper() {}\n")), None);
    let local =
        edit(&project, "src/relation.rs", "pub fn relations_of() {}", "pub fn relations_of() {\n    let count = 1;\n}");
    assert_eq!(answer(&project, &local), None);
}

/// A concept that avoids `car` for itself and `retired` for `decommissioned`.
const VEHICLE: &str = "+++\nconcept = \"Vehicle\"\ntier = \"kernel\"\n\
    avoid = [\"car\", { word = \"retired\", use = [\"decommissioned\"] }]\n+++\n\n\
    # Vehicle\n\nSomething that the fleet runs.\n";

/// Two names that the store's words make one are shown to each other, whichever comes second,
/// in the same file or in two: `retired_cars` reads `decommissioned_vehicles`.
#[test]
fn names_that_the_stores_words_make_one_are_shown_to_each_other() {
    let project = project();
    project.write(".concepts/vehicle.en-GB.md", VEHICLE);
    project.ok(&["adopt"]);
    project.write("src/fleet.rs", "pub fn retired_cars() {}\n");
    for path in ["src/other.rs", "src/fleet.rs"] {
        let last = project.read(path).lines().last().unwrap().to_owned() + "\n";
        let input = add(&project, path, &last, "pub fn decommissioned_vehicles() {}\n");
        let context = informed(answer(&project, &input));
        let reads =
            "`retired_cars` (function) at src/fleet.rs:1 reads `decommissioned_vehicles` in the concepts' own words";
        assert!(context.contains(reads), "{path}: {context}");
    }
    project.write("src/fleet.rs", "pub fn decommissioned_vehicles() {}\n");
    let input = add(&project, "src/other.rs", "pub fn other() {}\n", "pub fn retired_cars() {}\n");
    let context = informed(answer(&project, &input));
    let borne = "`decommissioned_vehicles`, which `decommissioned_vehicles` (function) at src/fleet.rs:1 bears already";
    assert!(context.contains(borne), "{context}");
    assert!(!context.contains("reads `decommissioned_vehicles`"), "said once: {context}");
}

/// The guidance reads the edited file as the edit leaves it: renaming a name in place to the
/// one that the store's words give it is not told that the old name reads the same.
#[test]
fn a_name_renamed_in_place_is_not_its_own_synonym() {
    let project = project();
    project.write(".concepts/vehicle.en-GB.md", VEHICLE);
    project.ok(&["adopt"]);
    project.write("src/fleet.rs", "pub fn retired_cars() {}\n");
    let rename = edit(&project, "src/fleet.rs", "pub fn retired_cars() {}", "pub fn decommissioned_vehicles() {}");
    assert_eq!(answer(&project, &rename), None);
}

/// Only an item of the same kind and scope moves: a free function's name standing elsewhere
/// as a method, or as a type, leaves the refusal in place. What the hook lets through as a
/// copy, the sweep still fails, since it judges every file as it stands.
#[test]
fn a_name_of_another_kind_or_scope_elsewhere_still_refuses() {
    let project = project();
    project.write(
        "src/legacy.rs",
        "pub struct Row;\n\nimpl Row {\n    pub fn node_count() {}\n}\n\npub struct NodeCount;\n",
    );
    let free = add(&project, "src/relation.rs", "pub fn relations_of() {}\n", "pub fn node_count() {}\n");
    denied(answer(&project, &free));
    project.write("src/other.rs", "pub fn other() {}\n\npub fn node_count() {}\n");
    informed(answer(&project, &free));
    project.write("src/relation.rs", &format!("{SOURCE}\npub fn node_count() {{}}\n"));
    let sweep = project.run(&["sweep"], "");
    assert_ne!(sweep.code(), 0, "{}", sweep.stdout());
    assert!(
        sweep.stdout().lines().any(|line| line.starts_with("error: src/relation.rs") && line.contains("node_count")),
        "{}",
        sweep.stdout()
    );
}

/// The hook's answer to an input, with the store's own cache folder, `.concepts/.cache/`, as a
/// project has it, rather than the folder that every test of the run shares.
fn cached(project: &Project, input: &Value) -> Option<Value> {
    project.write("input.json", &input.to_string());
    let run = project.shell("FOUR_LOOPS_CACHE=.concepts/.cache four-loops hook claude < input.json");
    assert_eq!(run.code(), 0, "{}", run.stderr());
    let stdout = run.stdout();
    (!stdout.trim().is_empty()).then(|| serde_json::from_str(&stdout).expect("one JSON object"))
}

/// The bearers that a guided edit parsed are kept in the store's cache for the next call, and
/// the cache never answers for a file that changed since, even to a text of the same length:
/// a name that stood in another file and no longer does is refused again.
#[test]
fn a_cached_tree_follows_every_change_to_its_files() {
    let project = project();
    project.write("src/legacy.rs", "pub fn node_count() -> usize {\n    0\n}\n");
    let moved =
        add(&project, "src/relation.rs", "pub fn relations_of() {}\n", "pub fn node_count() -> usize {\n    0\n}\n");
    informed(cached(&project, &moved));
    assert!(project.root().join(".concepts/.cache/bearers.json").is_file());
    project.write("src/legacy.rs", "pub fn edge_count() -> usize {\n    0\n}\n");
    denied(cached(&project, &moved));
}

/// A cache that does not read is parsed again and written anew, and the hook answers as it
/// would without one.
#[test]
fn a_cache_that_does_not_read_is_parsed_again() {
    let project = project();
    project.write(".concepts/.cache/bearers.json", "{ not a cache");
    project.write("src/legacy.rs", "pub fn node_count() -> usize {\n    0\n}\n");
    let moved =
        add(&project, "src/relation.rs", "pub fn relations_of() {}\n", "pub fn node_count() -> usize {\n    0\n}\n");
    let context = informed(cached(&project, &moved));
    assert!(context.contains("src/legacy.rs:1"), "{context}");
    let cache = project.read(".concepts/.cache/bearers.json");
    assert!(serde_json::from_str::<Value>(&cache).is_ok(), "written anew: {cache}");
}

/// A text that the cache holds is not parsed again, and a cache that another build wrote is
/// not read: with the cache's bearers of `src/legacy.rs` renamed, the name no longer stands
/// there, until the cache claims another build.
#[test]
fn a_text_in_the_cache_is_not_parsed_again_by_the_same_build() {
    let project = project();
    project.write("src/legacy.rs", "pub fn node_count() -> usize {\n    0\n}\n");
    let moved =
        add(&project, "src/relation.rs", "pub fn relations_of() {}\n", "pub fn node_count() -> usize {\n    0\n}\n");
    informed(cached(&project, &moved));
    let path = ".concepts/.cache/bearers.json";
    project.write(path, &project.read(path).replace("\"node_count\"", "\"edge_total\""));
    denied(cached(&project, &moved));
    let mut cache: Value = serde_json::from_str(&project.read(path)).unwrap();
    // The build is more than the version, which a change of the adapter may leave as it was.
    assert_ne!(cache["build"], json!(env!("CARGO_PKG_VERSION")), "{cache}");
    cache["build"] = json!("another build");
    project.write(path, &cache.to_string());
    informed(cached(&project, &moved));
}

/// The cache keeps the last tree read: a file removed from the tree leaves it.
#[test]
fn a_deleted_file_leaves_the_cache() {
    let project = project();
    project.write("src/gone.rs", "pub fn vanishing_name() {}\n");
    let input = add(&project, "src/other.rs", "pub fn other() {}\n", "pub fn helper() {}\n");
    cached(&project, &input);
    assert!(project.read(".concepts/.cache/bearers.json").contains("vanishing_name"));
    std::fs::remove_file(project.root().join("src/gone.rs")).unwrap();
    cached(&project, &input);
    assert!(!project.read(".concepts/.cache/bearers.json").contains("vanishing_name"));
}

/// The hook never reads a wordnet: with the fixture set, an edit that adds a name holding a
/// synonym that the fixture gives Relation's name, `table`, which no entry avoids, answers
/// byte for byte as with no wordnet.
#[test]
fn the_hook_answers_alike_with_or_without_a_wordnet() {
    let project = project();
    let input = add(&project, "src/other.rs", "pub fn other() {}\n", "pub fn node_table() {}\n");
    project.write("input.json", &input.to_string());
    let wordnet = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/wordnet.xml");
    let without = project.shell("unset FOUR_LOOPS_WORDNET; four-loops hook claude < input.json");
    let with = project.shell(&format!("FOUR_LOOPS_WORDNET='{wordnet}' four-loops hook claude < input.json"));
    assert!(without.stdout().contains("node_table"), "{}", without.stdout());
    assert_eq!((with.code(), with.stdout(), with.stderr()), (without.code(), without.stdout(), without.stderr()));
}

/// The engine's Plan, which avoids `queue` bare and `schedule` in one sense, for `plan`.
const ENGINE_PLAN: &str = "+++\nconcept = \"Plan\"\ntier = \"kernel\"\n\
    avoid = [\"queue\", { word = \"schedule\", sense = \"for a plan\", use = [\"plan\"] }]\n\
    +++\n\n# Plan\n\nThe order in which writes run.\n";

/// The answering domain's own Plan, a concept of the same name, which avoids `schedule` alike.
const ANSWER_PLAN: &str = "+++\nconcept = \"Plan\"\ntier = \"kernel\"\n\
    avoid = [{ word = \"schedule\", sense = \"for a plan\", use = [\"plan\"] }]\n\
    +++\n\n# Plan\n\nThe steps of an answer.\n";

const ENGINE: &str = "pub struct Plan;\n\npub fn order() {}\n\npub fn schedule_writes() {}\n";

/// The project of `project`, with two sibling domains, each beside its code and recorded by
/// the root's lock: `src/engine`, whose Plan claims `plan.rs` and homes `Plan`, with an
/// operation; and `src/answer`, whose Plan of the same name claims its own `plan.rs`.
fn domains() -> Project {
    let project = project();
    project.write("src/engine/.concepts/plan.en-GB.md", ENGINE_PLAN);
    let engine =
        "[concept.Plan]\nhome = [\"Plan\"]\noperations = [\"order: orders the writes\"]\npaths = [\"plan.rs\"]\n";
    project.write("src/engine/.concepts/code.toml", engine);
    project.write("src/answer/.concepts/plan.en-GB.md", ANSWER_PLAN);
    project.write("src/answer/.concepts/code.toml", "[concept.Plan]\nhome = [\"Plan\"]\npaths = [\"plan.rs\"]\n");
    project.ok(&["adopt"]);
    project.write("src/engine/plan.rs", ENGINE);
    project.write("src/answer/plan.rs", "pub fn answer() {}\n");
    project
}

/// A word that a domain's entry avoids is judged in the files that the domain's store covers,
/// and nowhere else: its sibling hears nothing of it (`docs/reference/hook.md`).
#[test]
fn a_word_avoided_in_one_domain_is_silent_in_its_sibling() {
    let project = domains();
    let engine = denied(answer(&project, &add(&project, "src/engine/plan.rs", ENGINE, "pub fn queue_writes() {}")));
    assert!(engine.contains("`queue_writes` uses `queue`, a word that Plan rejects"), "{engine}");
    let sibling = informed(answer(
        &project,
        &add(&project, "src/answer/plan.rs", "pub fn answer() {}\n", "pub fn queue_writes() {}"),
    ));
    assert!(!sibling.contains("queue"), "{sibling}");
}

/// A domain's entry and `code.toml`, its paths read from the domain's folder, steer an edit of
/// the domain's code as the root's steer the root's.
#[test]
fn a_domain_entry_steers_an_edit_of_its_code() {
    let project = domains();
    let context = informed(answer(&project, &add(&project, "src/engine/plan.rs", ENGINE, "pub fn merge() {}")));
    let steering = "src/engine/plan.rs belongs to Plan: The order in which writes run.\n\
                    Reuse its operations before writing another:\n  - order: orders the writes";
    assert!(context.contains(steering), "{context}");
    assert!(!context.contains("Relation"), "{context}");
}

/// A sibling domain's type of one name is no twin, and its names no synonyms: each domain's
/// concepts are its own (`Stores::related`).
#[test]
fn a_concept_of_a_sibling_domain_is_no_twin_and_no_synonym() {
    let project = domains();
    let added =
        add(&project, "src/answer/plan.rs", "pub fn answer() {}\n", "pub struct Plan;\n\npub fn plan_writes() {}");
    let context = informed(answer(&project, &added));
    assert!(context.contains("src/answer/plan.rs belongs to Plan: The steps of an answer."), "{context}");
    assert!(!context.contains("src/engine"), "neither twin nor synonym: {context}");
    // Above the domains, the same names meet the engine's: a twin and a synonym.
    let root = "pub struct Plan;\n\npub fn plan_writes() {}\n";
    let above = denied(answer(&project, &write(&project, "src/plan.rs", root)));
    assert!(above.contains("`Plan` (struct) at src/engine/plan.rs:1"), "{above}");
}

/// A type of a domain whose name a type of a store above bears is a twin, which the sweep
/// would report.
#[test]
fn a_type_in_a_domain_is_a_twin_of_one_above() {
    let project = domains();
    let context = informed(answer(&project, &add(&project, "src/engine/plan.rs", ENGINE, "pub struct Relation;")));
    let twin = "`Relation` (struct) at src/relation.rs:1, in the home of Relation, is a type already";
    assert!(context.contains(twin), "{context}");
}

/// The names that the root's rulings retire are refused in every store's files.
#[test]
fn a_retired_name_is_refused_in_every_domain() {
    let project = domains();
    let engine = denied(answer(&project, &add(&project, "src/engine/plan.rs", ENGINE, "pub fn holder_count() {}")));
    let answer_file = "pub fn answer() {}\n";
    let sibling =
        denied(answer(&project, &add(&project, "src/answer/plan.rs", answer_file, "pub fn holder_count() {}")));
    for reason in [engine, sibling] {
        assert!(reason.contains("uses `Holder`, which R1 retired for `Piece`"), "{reason}");
    }
}

/// An edit of a domain's store is refused, naming the route by the file's managed path.
#[test]
fn an_edit_in_a_domain_store_is_refused_with_its_path() {
    let project = domains();
    let reason = denied(answer(&project, &edit(&project, "src/engine/.concepts/plan.en-GB.md", "writes", "steps")));
    let route = "`four-loops write src/engine/.concepts/plan.en-GB.md < copy`";
    assert!(reason.contains(route) && reason.contains("byte for byte"), "{reason}");
    refuses_writing(&project, &["echo x > src/engine/.concepts/plan.en-GB.md"]);
}

/// Two types of one name in sibling domains are twins when a home of a store above both names
/// the type: a home names a type by its name alone (`Stores::related`).
#[test]
fn a_home_of_a_store_above_both_makes_sibling_types_twins() {
    let project = domains();
    let homed = CODE.replace("home = [\"Relation\"]", "home = [\"Relation\", \"Plan\"]");
    assert_eq!(project.run(&["write", "code.toml"], &homed).code(), 0);
    let added = add(&project, "src/answer/plan.rs", "pub fn answer() {}\n", "pub struct Plan;");
    let context = informed(answer(&project, &added));
    assert!(context.contains("`Plan` (struct) at src/engine/plan.rs:1, in the home of"), "{context}");
}

/// An avoided word's `allow` names a concept of its entry's store or of a store below: the
/// root's word is free in a domain's concept's files; a domain's `allow` of the root's concept
/// is an error of `check`.
#[test]
fn an_allow_names_a_concept_of_its_store_or_below() {
    let project = domains();
    let relation = RELATION.replace("avoid = [", "avoid = [{ word = \"slot\", allow = [\"Plan\"] }, ");
    assert_eq!(project.run(&["write", "relation.en-GB.md"], &relation).code(), 0);
    // The edit is advised of `node`, which Relation rejects everywhere, and of no `slot`.
    let both = "pub fn slot_count() {}\npub fn node_count() {}";
    let free = informed(answer(&project, &add(&project, "src/engine/plan.rs", ENGINE, both)));
    assert!(free.contains("uses `node`, which Relation rejects") && !free.contains("slot"), "{free}");
    let elsewhere =
        informed(answer(&project, &add(&project, "src/other.rs", "pub fn other() {}\n", "pub fn slot_count() {}")));
    assert!(elsewhere.contains("uses `slot`, which Relation rejects"), "{elsewhere}");
    assert_eq!(project.run(&["check"], "").code(), 0, "the root's allow names a concept below");
    let upward = ENGINE_PLAN.replace("avoid = [", "avoid = [{ word = \"row\", allow = [\"Relation\"] }, ");
    assert_eq!(project.run(&["write", "src/engine/.concepts/plan.en-GB.md"], &upward).code(), 0);
    let check = project.run(&["check"], "").stdout();
    let told = "error: records: src/engine/.concepts/plan.en-GB.md: `row` is allowed in the files of Relation, which \
                no entry translates";
    assert!(check.contains(told), "{check}");
}

/// The hook knows the stores that the root's lock records: one written by hand, not yet adopted,
/// is unknown to it until `adopt` records it.
#[test]
fn a_store_not_yet_adopted_is_unknown_to_the_hook() {
    let project = project();
    project.write("src/lending/.concepts/plan.en-GB.md", ENGINE_PLAN);
    project.write("src/lending/.concepts/code.toml", "[concept.Plan]\nhome = [\"Plan\"]\npaths = [\"plan.rs\"]\n");
    project.write("src/lending/plan.rs", "pub fn order() {}\n");
    let input = add(&project, "src/lending/plan.rs", "pub fn order() {}\n", "pub fn queue_writes() {}");
    assert_eq!(answer(&project, &input), None);
    project.ok(&["adopt"]);
    assert!(denied(answer(&project, &input)).contains("`queue_writes` uses `queue`, a word that Plan rejects"));
}
