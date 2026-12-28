// SPDX-License-Identifier: EUPL-1.2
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

/// What git sees changed, and every file of the repository but those of git and of its home.
fn state(project: &Project) -> [String; 2] {
    let root = project.root().display();
    let files = format!(
        "cd '{root}' && find . -path ./.git -prune -o -path ./.home -prune -o -type f -print | sort | xargs tail -n +1"
    );
    [project.git(&["status", "--porcelain", "-uall"]), project.shell(&files).stdout()]
}

/// A project before the guide: its folder in the repository, what its owner had in `CLAUDE.local.md`, and in git's
/// `info/exclude`.
type State = (&'static str, &'static str, &'static str);

/// The last has a folder whose name git would take for a pattern, and a rule without the end of its line.
const STATES: [State; 3] = [
    ("", "", "# Ours.\nsecret.env\n"),
    ("services/groceries", "Speak French.\n", "CLAUDE.local.md\nsecret.env\n"),
    ("apps/[id]", "", "secret.env"),
];

/// The project of a team, which has instructions of its own for agents. Each command runs in its folder.
fn groceries((folder, own, exclude): State) -> Project {
    let mut project = Project::new();
    project.within = folder.into();
    write(&project, "AGENTS.md", "# Groceries\n\nRun `make check`.\n");
    write(&project, "src/groceries/__init__.py", "\nclass Cart:\n    pass\n\n\nclass CartManager:\n    pass\n");
    write(&project, "src/groceries/api.py", "class CartItemDTO:\n    pass\n");
    write(&project, "secret.env", "KEY=1\n");
    project.write(".git/info/exclude", exclude);
    if !own.is_empty() {
        write(&project, "CLAUDE.local.md", own);
    }
    project.commit("Years of code");
    project
}

/// Writes a file of the project, its path from the project's folder.
fn write(project: &Project, file: &str, text: &str) {
    project.write(&project.within.join(file).to_string_lossy(), text);
}

fn read(project: &Project, file: &str) -> String {
    project.read(&project.within.join(file).to_string_lossy())
}

/// Follows the guide up to the first word accepted, for oneself, and gives what `accept` showed.
fn set_up(project: &Project) -> String {
    assert_eq!(project.shell(&blocks("## Set it up for yourself", "bash")[0]).code(), 0);
    write(project, "four-loops.toml", &blocks("## Set it up for yourself", "toml")[0]);
    write(project, "docs/words/README.md", &blocks("## Set it up for yourself", "markdown")[0]);
    assert_eq!(project.shell(&blocks("### Where the team has an `AGENTS.md`", "bash")[0]).code(), 0);
    write(project, "docs/words/basket/CONCEPT.md", &blocks("## Write the first word", "markdown")[0]);
    let run = project.at_terminal(&["accept"], "", &["yes"]);
    assert_eq!(run.code(), 0, "{}", run.stdout());
    run.stdout()
}

/// Leaves in `CLAUDE.local.md` what its owner had there, as a hand would, and removes it where that is nothing.
fn take_the_page_out(project: &Project, own: &str) {
    write(project, "CLAUDE.local.md", own);
    if own.is_empty() {
        std::fs::remove_file(project.root().join(&project.within).join("CLAUDE.local.md")).unwrap();
    }
}

#[test]
fn the_guide_gives_an_agent_the_words_and_shows_nobody_else() {
    for (folder, own, exclude) in STATES {
        let project = groceries((folder, own, exclude));
        let before = state(&project);
        let shown = set_up(&project);
        let console = &blocks("## Write the first word", "console")[0];
        let (_, end) = console.split_once("> yes\n").unwrap();
        assert!(shown.ends_with(end), "{shown}");
        let page = read(&project, "CLAUDE.local.md");
        let kept = format!("{own}\n@AGENTS.md\n\n<!-- four-loops:page");
        assert!(page.starts_with(&kept), "the owner's text and the team's instructions stand: {page}");
        assert!(page.contains(&blocks("## See what an agent is given", "markdown")[0]), "{page}");
        let asked = &blocks("## See what an agent is given", "console")[0];
        assert_eq!(project.ok(&["ask", "cart"]), asked.split_once("$ four-loops ask cart\n").unwrap().1);
        let checked = project.ok(&["check"]);
        assert!(checked.ends_with("passed; nothing awaits the owner\n") && !checked.contains("note: "), "{checked}");
        assert_eq!(state(&project)[0], before[0], "git shows nothing of it in {folder:?}");
    }
}

#[test]
fn the_guide_takes_it_all_out_again() {
    for (folder, own, exclude) in STATES {
        let project = groceries((folder, own, exclude));
        let before = state(&project);
        set_up(&project);
        project.ok(&["ask", "cart"]);
        assert!(project.root().join(".git/four-loops").exists(), "the journal");
        assert_eq!(project.shell(&blocks("## Take it out", "bash")[0]).code(), 0);
        take_the_page_out(&project, own);
        project.write(".git/info/exclude", exclude);
        assert_eq!(state(&project), before);
        assert!(!project.root().join(".git/four-loops").exists());
    }
}

#[test]
fn the_guide_gives_it_to_the_project() {
    for (folder, own, exclude) in STATES {
        let project = groceries((folder, own, exclude));
        set_up(&project);
        take_the_page_out(&project, own);
        project.write(".git/info/exclude", exclude);
        write(&project, "four-loops.toml", "concepts = \"docs/words\"\n");
        assert!(project.ok(&["page"]).contains("written: AGENTS.md\nThis is made from the entries: commit it."));
        let agents = read(&project, "AGENTS.md");
        assert!(agents.starts_with("# Groceries\n\nRun `make check`.\n\n<!-- four-loops:page"), "{agents}");
        project.git(&["add", "four-loops.toml", "AGENTS.md", "docs/words", ".four-loops"]);
        project.git(&["commit", "-q", "--no-gpg-sign", "-m", "Take the words"]);
        assert_eq!(state(&project)[0], "", "the guide names every file");
        let clone =
            format!("git clone -q '{0}' '{0}/.home/clone' && cd '{0}/.home/clone/{folder}'", project.root().display());
        let checked = project.shell(&format!("{clone} && four-loops check"));
        assert!(checked.stdout().ends_with("passed; nothing awaits the owner\n"), "{}", checked.stdout());
    }
}
