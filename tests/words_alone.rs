//! The guide on taking the words alone, `docs/how-to/take-the-words-alone.md`, followed from its first command to its last:
//! what it says to type is typed, and what it shows is compared.

mod common;

use common::Project;

const GUIDE: &str = include_str!("../docs/how-to/take-the-words-alone.md");

/// The blocks of this language under this heading, in their order. A line of a block is no heading of the guide's.
fn blocks(heading: &str, language: &str) -> Vec<String> {
    let (mut under, mut within, mut blocks) = ("", None, Vec::new());
    for line in GUIDE.lines() {
        match (line.strip_prefix("```"), within) {
            (Some(opens), None) => {
                within = Some(under == heading && opens == language);
                blocks.extend((within == Some(true)).then(String::new));
            }
            (Some(_), Some(_)) => within = None,
            (None, None) if line.starts_with('#') => under = line,
            (None, Some(true)) => *blocks.last_mut().unwrap() += &format!("{line}\n"),
            (None, _) => {}
        }
    }
    blocks
}

/// What git sees changed, and every file of the project but those of git and of its home.
fn state(project: &Project) -> [String; 2] {
    let files =
        project.shell("find . -path ./.git -prune -o -path ./.home -prune -o -type f -print | sort | xargs cat");
    [project.git(&["status", "--porcelain", "-uall"]), files.stdout()]
}

fn accept(project: &Project) -> String {
    let run = project.at_terminal(&["accept"], "", &["yes"]);
    assert_eq!(run.code(), 0, "{}", run.stdout());
    run.stdout()
}

/// A project of a team, which has instructions of its own for agents.
fn billing() -> Project {
    let project = Project::new();
    project.write("AGENTS.md", "# Billing\n\nRun `make check`.\n");
    project.write("src/billing/__init__.py", "\nclass Bill:\n    pass\n");
    project.write(".git/info/exclude", "# Ours.\n");
    project.commit("Years of code");
    project
}

/// Follows the guide up to the first word accepted, for oneself, and gives what `accept` showed.
fn set_up(project: &Project) -> String {
    assert_eq!(project.shell(&blocks("## Set it up for yourself", "bash")[0]).code(), 0);
    project.write("four-loops.toml", &blocks("## Set it up for yourself", "toml")[0]);
    project.write("docs/words/README.md", &blocks("## Set it up for yourself", "markdown")[0]);
    assert_eq!(project.shell(&blocks("### Where the team has an `AGENTS.md`", "bash")[0]).code(), 0);
    project.write("docs/words/invoice/CONCEPT.md", &blocks("## Write the first word", "markdown")[0]);
    accept(project)
}

#[test]
fn the_guide_gives_an_agent_the_words_and_shows_nobody_else() {
    let project = billing();
    let before = state(&project);
    let shown = set_up(&project);
    let console = &blocks("## Write the first word", "console")[0];
    let (_, end) = console.split_once("> yes\n").unwrap();
    assert!(shown.ends_with(end), "{shown}");
    let page = project.read("CLAUDE.local.md");
    assert!(page.starts_with("@AGENTS.md\n\n<!-- four-loops:page"), "the team's instructions stand: {page}");
    assert!(page.contains(&blocks("## See what an agent is given", "markdown")[0]), "{page}");
    let asked = &blocks("## See what an agent is given", "console")[0];
    assert_eq!(project.ok(&["ask", "bill"]), asked.split_once("$ four-loops ask bill\n").unwrap().1);
    assert!(project.ok(&["check"]).ends_with("passed; nothing awaits the owner\n"));
    assert_eq!(state(&project)[0], before[0], "git shows nothing of it");
}

#[test]
fn the_guide_takes_it_all_out_again() {
    let project = billing();
    let before = state(&project);
    set_up(&project);
    project.ok(&["ask", "bill"]);
    assert!(project.root().join(".git/four-loops").exists(), "the journal");
    assert_eq!(project.shell(&blocks("## Take it out", "bash")[0]).code(), 0);
    // The rest is by hand: here the page's file holds nothing else of the owner's.
    std::fs::remove_file(project.root().join("CLAUDE.local.md")).unwrap();
    project.write(".git/info/exclude", "# Ours.\n");
    assert_eq!(state(&project), before);
    assert!(!project.root().join(".git/four-loops").exists());
}

#[test]
fn the_guide_gives_it_to_the_project() {
    let project = billing();
    set_up(&project);
    project.write(".git/info/exclude", "# Ours.\n");
    project.write("four-loops.toml", "concepts = \"docs/words\"\n");
    std::fs::remove_file(project.root().join("CLAUDE.local.md")).unwrap();
    assert!(project.ok(&["page"]).contains("written: AGENTS.md\nThis is made from the entries: commit it."));
    assert!(project.read("AGENTS.md").starts_with("# Billing\n\nRun `make check`.\n\n<!-- four-loops:page"));
    project.git(&["add", "four-loops.toml", "AGENTS.md", "docs/words", ".four-loops"]);
    project.git(&["commit", "-q", "--no-gpg-sign", "-m", "Take the words"]);
    assert_eq!(state(&project)[0], "", "the guide names every file");
    let clone = project.shell("git clone -q . .home/clone && cd .home/clone && four-loops check");
    assert!(clone.stdout().ends_with("passed; nothing awaits the owner\n"), "{}\n{}", clone.stdout(), clone.stderr());
}
