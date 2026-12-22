//! When a subagent starts without the project's instructions, it is given the page that they hold, as
//! `docs/reference/hook.md` says. The page is read as it stands, and nothing of it is written again.

use std::path::Path;

use super::project;
use crate::page;
use crate::shared::file;

/// The characters of a page that is given whole: Claude Code cuts a context of more than 10,000.
const LONGEST: usize = 9_900;

/// What a subagent that starts in this folder is told: the page of the project, or where to read it when it is
/// long; none where the project has no page.
pub fn page(folder: &Path) -> Option<String> {
    let host = project::root(folder)?.join(page::HOST);
    let page = page::text(&file::read(&host).ok()?)?;
    if page.chars().count() > LONGEST {
        return Some(format!(
            "this project's words and rules are the page of concepts in {}: read it before anything else",
            host.display()
        ));
    }
    Some(format!("this project's words and rules, the page of its {}.\n\n{page}", page::HOST))
}
