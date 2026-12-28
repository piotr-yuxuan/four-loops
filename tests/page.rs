// SPDX-License-Identifier: EUPL-1.2
//! The page of concepts and the folders' files, written by `four-loops page` and by `four-loops accept`, and
//! compared by `four-loops check`. Expectations come from `docs/reference/page.md` and from the section *page* of
//! `docs/reference/commands.md`.

mod common;

use common::{Project, entry};

const HOST: &str = "AGENTS.md";
const ENTRY: &str = "src/shelf/CONCEPT.md";
const FOLDER_FILE: &str = "src/shelf/CLAUDE.md";
const SHELF: &str =
    "- **Shelf** (`src/shelf/`): keep books where a reader finds them. Done only there: deciding where a book stands.";
const LOAN: &str =
    "- **Loan** (`src/loan/`): keep books where a reader finds them. Done only there: deciding where a book stands.";
const ABOVE: &str = "\nThe concepts, each with its folder:\n\n";

/// A project whose two concepts, *Shelf* and *Loan*, the owner accepted, all of it committed.
fn accepted() -> Project {
    let project = Project::new();
    project.configure("");
    project.concept("shelf", &entry("Shelf"), None);
    project.concept("loan", &entry("Loan"), None);
    accept(&project, &["yes", "yes"]);
    project.commit("Define a shelf and a loan");
    project
}

fn accept(project: &Project, lines: &[&str]) -> String {
    let run = project.at_terminal(&["accept"], "", lines);
    assert_eq!(run.code(), 0, "{}", run.stdout());
    run.stdout()
}

/// What a check says of the page, with its level, once its exit status is the one expected.
fn said(project: &Project, status: i32) -> Vec<String> {
    let lines = project.run(&["check"], "").lines(status);
    lines.into_iter().filter(|line| line.contains(": page: ")).collect()
}

fn stale(file: &str) -> String {
    format!("error: page: {file} is out of step with the entries: run `four-loops page`, then commit what it writes")
}

fn awaiting(file: &str) -> String {
    format!(
        "note: page: {file} is out of step with an entry that awaits the owner, whose `accept` writes it again. For a \
         new concept, run `four-loops page` now and commit what it writes, so that other agents find it"
    )
}

/// What is said of a link on the way to a file that is to be written, after its path.
const LINKED: &str = "is a link, and it lacks what four-loops needs there. Put a file or a folder in its place";

/// Replaces a text that a file of the project holds.
fn edit(project: &Project, file: &str, from: &str, to: &str) {
    let text = project.read(file);
    assert!(text.contains(from), "{file} holds {from:?}:\n{text}");
    project.write(file, &text.replace(from, to));
}

fn remove(project: &Project, file: &str) {
    std::fs::remove_file(project.root().join(file)).unwrap();
}

#[test]
fn a_line_edited_by_hand_puts_the_page_out_of_step() {
    let project = accepted();
    assert_eq!(said(&project, 0), Vec::<String>::new());
    let whole = project.read(HOST);
    for (from, to) in [
        ("**Shelf** (`src/shelf/`): keep books", "**Shelf** (`src/shelf/`): keep papers"),
        (&format!("{SHELF}\n"), ""),
        ("## The words of this project", "## Some words"),
        (SHELF, &format!("{SHELF}\n{SHELF}")),
        // The sentence that heads the lines, moved below them.
        (&format!("{ABOVE}{LOAN}\n{SHELF}\n"), &format!("{LOAN}\n{SHELF}\n{ABOVE}")),
    ] {
        edit(&project, HOST, from, to);
        assert_eq!(said(&project, 1), [stale(HOST)], "{to}");
        project.write(HOST, &whole);
    }
    remove(&project, HOST);
    assert_eq!(said(&project, 1), [stale(HOST)]);
}

/// What `page` prints when it wrote these files, as `docs/reference/commands.md` shows it.
fn written(files: &[&str]) -> String {
    let lines: String = files.iter().map(|file| format!("written: {file}\n")).collect();
    lines
        + "This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.\n"
}

#[test]
fn page_mends_what_is_out_of_step() {
    let project = accepted();
    let whole = project.read(HOST);
    assert!(whole.contains(&format!("\n\n{LOAN}\n{SHELF}\n<!-- /four-loops:page -->\n")), "by folder: {whole}");
    edit(&project, HOST, "keep books", "keep papers");
    project.write(FOLDER_FILE, "Mind the books.\n");
    assert_eq!(project.ok(&["page"]), written(&[HOST, FOLDER_FILE]));
    assert_eq!(project.read(FOLDER_FILE), "Mind the books.\n\n@CONCEPT.md\n", "what somebody wrote is kept");
    assert_eq!((project.read(HOST), said(&project, 0)), (whole, vec![]));
    assert!(!project.ok(&["page"]).contains("written: "), "nothing is left to write");
    project.git(&["mv", "src/shelf", "src/furniture"]);
    assert_eq!(said(&project, 1), [stale(HOST)], "a concept that moved awaits nobody");
    project.ok(&["page"]);
    assert!(project.read(HOST).contains("- **Shelf** (`src/furniture/`): "));
    said(&project, 0);
}

#[test]
fn the_text_outside_the_marks_stays_as_it_was() {
    let project = accepted();
    let page = project.read(HOST);
    let around = |page: &str| format!("# A library\r\n\n  Text.\t\n{page}\nMore <!-- text -->\n\n\nNo end of line");
    project.write(HOST, &around(&page.replace("keep books", "keep papers")));
    project.ok(&["page"]);
    assert_eq!(project.read(HOST), around(&page));
}

#[test]
fn a_host_without_marks_gets_the_page_at_its_end() {
    let project = accepted();
    let page = project.read(HOST);
    project.write(HOST, "# A library\n");
    assert_eq!(said(&project, 1), [stale(HOST)]);
    project.ok(&["page"]);
    assert_eq!(project.read(HOST), format!("# A library\n\n{page}"));
}

#[test]
fn a_host_that_does_not_exist_is_created() {
    let project = accepted();
    let page = project.read(HOST);
    remove(&project, HOST);
    assert_eq!(project.ok(&["page"]), written(&[HOST]));
    assert_eq!(project.read(HOST), page);
}

#[test]
fn a_host_that_is_a_link_stays_one() {
    let project = accepted();
    let page = project.read(HOST);
    remove(&project, HOST);
    project.write("CLAUDE.md", "# A library\n");
    project.shell("ln -s CLAUDE.md AGENTS.md").lines(0);
    assert_eq!(said(&project, 1), [stale("CLAUDE.md")]);
    assert_eq!(project.ok(&["page"]), written(&["CLAUDE.md"]));
    assert!(project.root().join(HOST).is_symlink());
    assert_eq!(project.read("CLAUDE.md"), format!("# A library\n\n{page}"));
}

/// What such a link leads to may serve other projects, and a copy in its place would drift from it.
#[test]
fn a_link_that_the_page_cannot_be_written_through_stops_page_and_fails_the_check() {
    let elsewhere = tempfile::tempdir().unwrap();
    let ours = elsewhere.path().join("ours.md");
    std::fs::write(&ours, "Ours.\n").unwrap();
    for (link, to, reason) in [
        (HOST, ours.to_str().unwrap(), "is a link out of the project: put a file in its place"),
        (HOST, "nowhere.md", "is a link out of the project: put a file in its place"),
        (FOLDER_FILE, "AGENTS.md", LINKED),
    ] {
        let project = accepted();
        project.write("src/shelf/AGENTS.md", "Mind the books.\n");
        remove(&project, link);
        remove(&project, "src/loan/CLAUDE.md");
        std::os::unix::fs::symlink(to, project.root().join(link)).unwrap();
        assert_eq!(said(&project, 1), [format!("error: page: {link} {reason}")]);
        let run = project.run(&["page"], "");
        assert_eq!((run.code(), run.stdout()), (1, String::new()));
        assert_eq!(run.stderr(), format!("error: nothing is written: {link} {reason}\n"));
        // An acceptance stands all the same, and says it.
        edit(&project, ENTRY, "Keep books", "Hide books");
        let screen = accept(&project, &["yes"]);
        assert!(screen.contains("Accepted: Shelf.") && screen.contains(&format!("{link} {reason}")), "{screen}");
        assert_eq!(std::fs::read_link(project.root().join(link)).unwrap(), std::path::Path::new(to));
        assert_eq!(project.read("src/shelf/AGENTS.md"), "Mind the books.\n");
        assert_eq!(std::fs::read_to_string(&ours).unwrap(), "Ours.\n");
        assert!(!project.root().join("src/loan/CLAUDE.md").exists(), "nothing at all is written");
    }
}

/// `docs/reference/acceptance.md`: an entry that does not read awaits nobody until it is mended.
#[test]
fn what_an_entry_that_does_not_read_puts_out_of_step_awaits_nobody() {
    let project = accepted();
    project.write("src/photo/CONCEPT.md", "# Photo\n");
    assert_eq!(said(&project, 1), Vec::<String>::new(), "neither `accept` nor `page` would mend it");
    project.write("src/photo/CONCEPT.md", &entry("Photo"));
    assert_eq!(said(&project, 0), [awaiting(HOST)], "once for all that waits");
    // Where the proposal alone does not read, `page` goes by the entry that it is to replace.
    project.write("src/photo/CONCEPT.proposed.md", "# Photo\n");
    assert_eq!(said(&project, 1), [stale(HOST), stale("src/photo/CLAUDE.md")]);
    project.ok(&["page"]);
    assert_eq!(said(&project, 1), Vec::<String>::new());
}

#[test]
fn a_folder_that_is_a_link_stops_page_and_fails_the_check() {
    let project = accepted();
    project.shell("mv src code && ln -s code src").lines(0);
    assert_eq!(said(&project, 0), Vec::<String>::new(), "nothing is to be written through it");
    remove(&project, FOLDER_FILE);
    let reason = format!("src {LINKED}");
    assert_eq!(said(&project, 1), [format!("error: page: {reason}")]);
    let run = project.run(&["page"], "");
    assert_eq!((run.code(), run.stderr()), (1, format!("error: nothing is written: {reason}\n")));
}

#[test]
fn a_folders_file_that_is_a_link_and_imports_the_entry_is_in_step() {
    let project = accepted();
    remove(&project, FOLDER_FILE);
    project.write("src/shelf/AGENTS.md", "Mind the books.\n@CONCEPT.md\n");
    std::os::unix::fs::symlink("AGENTS.md", project.root().join(FOLDER_FILE)).unwrap();
    assert_eq!(said(&project, 0), Vec::<String>::new());
    project.ok(&["page"]);
    assert!(project.root().join(FOLDER_FILE).is_symlink());
}

#[test]
fn marks_that_are_no_pair_stop_page_and_fail_the_check() {
    let project = accepted();
    remove(&project, FOLDER_FILE);
    edit(&project, HOST, "<!-- /four-loops:page -->\n", "");
    let before = project.read(HOST);
    let found = said(&project, 1);
    assert!(found[0].starts_with("error: page: AGENTS.md:1: "), "{found:#?}");
    let run = project.run(&["page"], "");
    assert_eq!((run.code(), run.stdout()), (1, String::new()));
    assert!(run.stderr().contains("AGENTS.md:1: "), "{}", run.stderr());
    assert_eq!((project.read(HOST), project.root().join(FOLDER_FILE).exists()), (before, false));
}

#[test]
fn page_writes_nothing_while_an_entry_does_not_read() {
    let project = accepted();
    edit(&project, HOST, "keep books", "keep papers");
    let before = project.read(HOST);
    edit(&project, ENTRY, "## State", "## Status");
    let run = project.run(&["page"], "");
    assert_eq!((run.code(), run.stdout()), (1, String::new()));
    assert!(run.stderr().contains(&format!("{ENTRY}:1: no section \"State\"")), "{}", run.stderr());
    assert_eq!(project.read(HOST), before);
    // The line of the entry that does not read is not compared, and that of the other is.
    assert_eq!(said(&project, 1), [stale(HOST)]);
    edit(&project, HOST, &LOAN.replace("keep books", "keep papers"), LOAN);
    assert_eq!(said(&project, 1), Vec::<String>::new());
}

#[test]
fn each_folder_imports_its_entry() {
    let project = accepted();
    for folder in ["shelf", "loan"] {
        let text = project.read(&format!("src/{folder}/CLAUDE.md"));
        assert_eq!(
            text,
            "<!-- Written by `four-loops page`, which keeps what you add; what the concept means is in CONCEPT.md. -->\n\
             @CONCEPT.md\n"
        );
    }
}

#[test]
fn a_folders_file_that_does_not_import_the_entry_is_out_of_step() {
    let project = accepted();
    let whole = project.read(FOLDER_FILE);
    project.write(FOLDER_FILE, &whole.replace('\n', "\r\n"));
    assert_eq!(said(&project, 0), Vec::<String>::new(), "a checkout on Windows");
    project.write(FOLDER_FILE, "Mind the books.\n@CONCEPT.md\n");
    assert_eq!(said(&project, 0), Vec::<String>::new(), "what somebody adds is theirs");
    project.write(FOLDER_FILE, "Mind the books.\n");
    assert_eq!(said(&project, 1), [stale(FOLDER_FILE)]);
    remove(&project, FOLDER_FILE);
    assert_eq!(said(&project, 1), [stale(FOLDER_FILE)]);
}

#[test]
fn accept_keeps_what_somebody_wrote_in_a_folders_file() {
    let project = accepted();
    project.concept("late", &entry("Late loan"), None);
    project.write("src/late/CLAUDE.md", "Mind the late ones.\n");
    let screen = accept(&project, &["yes"]);
    assert!(screen.contains("Accepted: Late loan."), "{screen}");
    assert_eq!(project.read("src/late/CLAUDE.md"), "Mind the late ones.\n\n@CONCEPT.md\n");
    assert_eq!(said(&project, 0), Vec::<String>::new());
}

#[test]
fn a_page_out_of_step_by_what_awaits_the_owner_does_not_fail() {
    let project = accepted();
    let page = project.read(HOST);
    // Edited in place.
    edit(&project, ENTRY, "Keep books", "Hide books");
    assert_eq!(said(&project, 0), [awaiting(HOST)]);
    edit(&project, HOST, LOAN, "- **Loan** (`src/loan/`): edited by hand.");
    assert_eq!(said(&project, 1), [stale(HOST)], "a line whose concept awaits nothing");
    project.write(HOST, &page);
    // New.
    project.concept("late", &entry("Late loan"), None);
    assert_eq!(said(&project, 0), [awaiting(HOST)], "once, though the file of its folder lacks too");
    // Gone.
    std::fs::remove_dir_all(project.root().join("src/late")).unwrap();
    std::fs::remove_dir_all(project.root().join("src/shelf")).unwrap();
    assert_eq!(said(&project, 0), [awaiting(HOST)]);
    // Two lines, and one thing to say for the owner.
    let verdict = project.run(&["check"], "").lines(0).pop().unwrap();
    assert!(verdict.starts_with("passed; 1 awaits the owner: "), "{verdict}");
}

/// The case met on 22 December 2026: a session that starts before the owner answers invents a word of its own.
#[test]
fn the_page_names_a_concept_that_is_only_proposed() {
    let project = accepted();
    project.write("src/late/CONCEPT.proposed.md", &entry("Late loan").replace("Keep books", "Hide books"));
    assert_eq!(project.ok(&["page"]), written(&[HOST]), "and no file in its folder");
    let page = project.read(HOST);
    let late = "- **Late loan** (`src/late/`): only proposed. Its text waits for the owner in `CONCEPT.proposed.md`.";
    assert!(page.contains(&format!("\n\n{LOAN}\n{SHELF}\n{late}\n<!-- /four-loops:page -->\n")), "{page}");
    assert!(!page.contains("hide books"), "{page}");
    assert_eq!(said(&project, 0), Vec::<String>::new());
    // The owner's no takes the line away, and the line for git keeps that.
    let run = project.at_terminal(&["decline", "late"], "", &[]);
    assert_eq!(run.code(), 0, "{}", run.stdout());
    assert_eq!((project.read(HOST).contains("Late loan"), said(&project, 0)), (false, vec![]));
}

#[test]
fn a_page_that_lacks_a_proposed_concept_awaits_the_owner() {
    let project = accepted();
    project.write("src/late/CONCEPT.proposed.md", &entry("Late loan"));
    assert_eq!(said(&project, 0), [awaiting(HOST)]);
    // Also on a page that has no line yet.
    let project = Project::new();
    project.configure("");
    project.write("src/late/CONCEPT.proposed.md", &entry("Late loan"));
    assert_eq!(said(&project, 0), [awaiting(HOST)]);
    accept(&project, &["yes"]);
    assert!(project.read(HOST).contains("- **Late loan** (`src/late/`): keep books where"));
    assert_eq!(said(&project, 0), Vec::<String>::new());
}

/// The proposal of a change changes nothing before it is accepted, so that it excuses nothing either.
#[test]
fn a_proposal_leaves_the_page_as_the_entry_gives_it() {
    let project = accepted();
    project.write("src/shelf/CONCEPT.proposed.md", &entry("Shelf").replace("Keep books", "Hide books"));
    assert_eq!(said(&project, 0), Vec::<String>::new());
    assert!(!project.ok(&["page"]).contains("written: "));
    edit(&project, HOST, SHELF, "- **Shelf** (`src/shelf/`): edited by hand.");
    assert_eq!(said(&project, 1), [stale(HOST)]);
}

#[test]
fn accept_writes_the_page_again_and_keeps_it_in_git() {
    let project = accepted();
    project.write("src/shelf/CONCEPT.proposed.md", &entry("Shelf").replace("Keep books", "Hide books"));
    let screen = accept(&project, &["yes"]);
    assert!(project.read(HOST).contains("- **Shelf** (`src/shelf/`): hide books where a reader finds them."));
    assert_eq!(said(&project, 0), Vec::<String>::new());
    assert_eq!(project.shell(screen.lines().last().unwrap()).code(), 0, "{screen}");
    assert_eq!(project.git(&["status", "--porcelain", "-uall"]), "");
}

#[test]
fn an_acceptance_stands_while_another_entry_does_not_read() {
    let project = accepted();
    edit(&project, "src/loan/CONCEPT.md", "## State", "## Status");
    edit(&project, ENTRY, "Keep books", "Hide books");
    let run = project.at_terminal(&["accept", "shelf"], "", &["yes"]);
    assert_eq!(run.code(), 0, "{}", run.stdout());
    assert!(run.stdout().contains("Accepted: Shelf."), "{}", run.stdout());
    assert!(run.stdout().contains("src/loan/CONCEPT.md:1: no section \"State\""), "{}", run.stdout());
    assert!(run.stdout().lines().last().unwrap().contains("commit -m 'Accept Shelf'"), "{}", run.stdout());
}

/// A project that has words and no walls, whose concept *Pantry* the owner accepted.
fn words(more: &str) -> Project {
    let project = Project::new();
    project.configure_words(more);
    let pantry = entry("Pantry")
        .replace("Keep books where a reader finds them.", "Know what is at home, so that nothing is bought twice.")
        .replace("Deciding where a book stands.", "Deciding what is at home.")
        .replace("\n## What it is not", "\n## Words to avoid\n\n- stock: say pantry\n\n## What it is not");
    project.write("docs/words/pantry/CONCEPT.md", &pantry);
    accept(&project, &["yes"]);
    project
}

/// The whole of it: whatever it says of folders, no line sends an agent's code into the documentation.
#[test]
fn the_page_without_walls_is_this_text() {
    let project = words("");
    let reference = include_str!("../docs/reference/page.md");
    let example = reference.split("```markdown\n").find(|text| text.contains("The words, each with")).unwrap();
    assert_eq!(project.read(HOST), example.split("```").next().unwrap());
    assert_eq!(said(&project, 0), Vec::<String>::new());
    edit(&project, HOST, "Done by it alone: ", "Done only there: ");
    assert_eq!(said(&project, 1), [stale(HOST)]);
}

#[test]
fn no_file_is_written_beside_an_entry_without_walls() {
    let project = words("");
    project.ok(&["page"]);
    assert_eq!(said(&project, 0), Vec::<String>::new());
    assert!(!project.root().join("docs/words/pantry/CLAUDE.md").exists());
}

/// Its agents would look for the file in vain.
#[test]
fn words_that_nobody_answers_for_are_noted() {
    let project = words("");
    remove(&project, "docs/words/README.md");
    let note =
        "note: page: docs/words/README.md is missing, where the page sends agents to know who answers for the words";
    assert_eq!(said(&project, 0), [note]);
}

/// A page of one's own, which nobody else is given: no other file of the project says anything of it.
#[test]
fn the_page_stands_in_the_file_that_the_settings_name() {
    let project = words("page = \"CLAUDE.local.md\"\n");
    assert!(!project.root().join(HOST).exists());
    let whole = project.read("CLAUDE.local.md");
    assert!(whole.contains("- **Pantry** (`docs/words/pantry/`): know what is at home"), "{whole}");
    assert_eq!(said(&project, 0), Vec::<String>::new());
    edit(&project, "CLAUDE.local.md", "know what", "see what");
    assert_eq!(said(&project, 1), [stale("CLAUDE.local.md")]);
    let written = "written: CLAUDE.local.md\nThis is made from the entries: commit it. What you wrote around it in \
                   `CLAUDE.local.md` stays.\n";
    assert_eq!(project.ok(&["page"]), written);
    assert_eq!(project.read("CLAUDE.local.md"), whole);
}

#[test]
fn a_page_outside_the_project_is_refused() {
    let project = words("");
    for (page, said) in [
        ("../ours.md", "is no path from the project's root to a place in it"),
        ("/tmp/ours.md", "is no path from the project's root to a place in it"),
        ("", "names no file that can hold it"),
        (".", "names no file that can hold it"),
        ("four-loops.toml", "names no file that can hold it"),
    ] {
        project.write("four-loops.toml", &format!("concepts = \"docs/words\"\npage = \"{page}\"\n"));
        for command in ["check", "page"] {
            let run = project.run(&[command], "");
            assert_eq!((run.code(), run.stdout().as_str()), (2, ""), "{page}");
            assert_eq!(run.stderr(), format!("error: four-loops.toml: page = {page:?} {said}\n"));
        }
    }
}

/// Agents go on reading them, and nothing writes them again.
#[test]
fn lines_left_in_agents_md_are_named() {
    let project = words("");
    let left = "error: page: AGENTS.md still holds a page, while four-loops.toml names CLAUDE.local.md for it: take out all \
                that stands from one marker to the other, which agents go on reading";
    project.write("four-loops.toml", "concepts = \"docs/words\"\npage = \"CLAUDE.local.md\"\n");
    project.ok(&["page"]);
    assert_eq!(said(&project, 1), [left]);
    project.write(HOST, "# A library\n");
    assert_eq!(said(&project, 0), Vec::<String>::new());
    // One file, by whichever name.
    remove(&project, HOST);
    project.shell("ln -s CLAUDE.local.md AGENTS.md").lines(0);
    assert_eq!(said(&project, 0), Vec::<String>::new());
}
