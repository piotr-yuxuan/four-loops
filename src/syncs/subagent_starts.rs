//! When a subagent starts without the project's instructions, it is given the page that they hold, as
//! `docs/reference/hook.md` says. The page is read as it stands, and nothing of it is written again.

use std::path::Path;

use super::project;
use crate::shared::file;

/// The file that holds the page, at the project's root.
const HOST: &str = "AGENTS.md";

/// How the lines before and after the page begin there.
const MARKS: [&str; 2] = ["<!-- four-loops:page", "<!-- /four-loops:page -->"];

/// The characters of a page that is given whole: Claude Code cuts a context of more than 10,000.
const LONGEST: usize = 9_900;

/// What a subagent that starts in this folder is told: the page of the project, or where to read it when it is
/// long; none where the project has no page.
pub fn page(folder: &Path) -> Option<String> {
    let host = project::root(folder)?.join(HOST);
    let text = file::read(&host).ok()?;
    let lines: Vec<&str> = text.lines().collect();
    let [opens, closes] = MARKS;
    let start = lines.iter().position(|line| line.starts_with(opens))? + 1;
    let length = lines[start..].iter().position(|line| line.starts_with(closes))?;
    let page = lines[start..start + length].join("\n");
    if page.chars().count() > LONGEST {
        return Some(format!(
            "this project's words and rules are the page in {}, between the lines `{opens}` and `{closes}`: read it \
             before anything else",
            host.display()
        ));
    }
    Some(format!("this project's words and rules, the page of its {HOST}.\n\n{page}"))
}
