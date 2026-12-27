// SPDX-License-Identifier: EUPL-1.2
//! What git is asked, and the line by which the owner keeps in it what they accepted or declined: four-loops itself
//! commits nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::terminal;
use crate::shared::path;

/// What git answers in a folder; none when it fails, as it does outside a repository.
pub fn git(folder: &Path, arguments: &[&str]) -> Option<String> {
    let output = Command::new("git").arg("-C").arg(folder).args(arguments).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Whether git ignores a file, a path from the root, and does not track it: it then refuses to be given it.
pub fn ignores(root: &Path, file: &str) -> bool {
    git(root, &["check-ignore", "-q", "--", file]).is_some()
}

/// What a command changed, for the line that keeps it in git.
#[derive(Default)]
pub struct Changed {
    /// What the owner accepted and declined, for the message of the commit: names, or `that Run is gone`.
    pub accepted: Vec<String>,
    pub declined: Vec<String>,
    /// How many records were removed that did not read, and whose name no concept bears.
    pub unread: usize,
    /// The files that git is to keep and those that are gone, from the root.
    pub written: BTreeSet<String>,
    pub removed: BTreeSet<String>,
    /// Once something made from the entries was written again, the files of every concept that the page names, from the
    /// root, each with the name of its concept.
    pub named: BTreeMap<String, String>,
}

impl Changed {
    /// Prints the line that keeps in git what changed, and that alone, whatever else is staged. While a merge or
    /// a pick is under way, git takes no commit of some files alone, and in a rebase such a commit would take the
    /// place of the one that is replayed: the line then adds them to it. A removed file that git does not track is
    /// no path that it knows. Outside git there is no such line, nor where git ignores all that was written: of what it
    /// ignores the owner is told, since the line leaves it out.
    ///
    /// With a page go the files of the concepts that it names and that the last commit does not hold, staged or not: the
    /// check would fail wherever the page came without them.
    pub fn kept(mut self, root: &Path) {
        // One that the page named may have been accepted since, and its proposal removed.
        self.named.retain(|file, _| !self.written.contains(file) && root.join(file).is_file());
        let named: Vec<&str> = self.named.keys().map(String::as_str).collect();
        let untracked = ["--literal-pathspecs", "ls-files", "-z", "--others", "--"].as_slice();
        let staged = ["--literal-pathspecs", "diff", "--cached", "-z", "--name-only", "--no-renames", "--relative"];
        let staged = [staged.as_slice(), &["--diff-filter=A", "--"]].concat();
        let new = [untracked, &staged].map(|asked| git(root, &[asked, &named].concat()).unwrap_or_default()).concat();
        self.named.retain(|file, _| new.split('\0').any(|new| new == file));
        self.written.extend(self.named.keys().cloned());
        // A round may write again a file that it removed: one concept took the name that another left.
        self.removed.retain(|file| !self.written.contains(file));
        let (ignored, written) = self.written.into_iter().partition::<BTreeSet<_>, _>(|file| ignores(root, file));
        self.written = written;
        if !ignored.is_empty() {
            let files = ignored.into_iter().collect::<Vec<_>>().join(", ");
            terminal::show(&format!("\nGit ignores {files}: no other worktree and no clone will have it.\n"));
        }
        let files = self.written.iter().chain(&self.removed).map(String::as_str);
        let asked: Vec<&str> = ["--literal-pathspecs", "ls-files", "-z", "--"].into_iter().chain(files).collect();
        let Some(tracked) = git(root, &asked) else { return };
        self.removed.retain(|file| tracked.split('\0').any(|tracked| tracked == file));
        let quoted =
            |files: &BTreeSet<String>| files.iter().map(|file| format!(" {}", terminal::quoted(file))).collect();
        let (written, removed): (String, String) = (quoted(&self.written), quoted(&self.removed));
        if written.is_empty() && removed.is_empty() {
            return;
        }
        let command = format!("git -C {}", terminal::quoted(&root.to_string_lossy()));
        let head = |head: &&str| git(root, &["rev-parse", "-q", "--verify", head]).is_some();
        // Git keeps a rebase under way in a folder, of one name or the other, and has neither of these heads then.
        let folder = |folder: &&str| {
            let place = git(root, &["rev-parse", "--git-path", folder]);
            place.is_some_and(|place| root.join(place.trim_end_matches('\n')).is_dir())
        };
        if ["MERGE_HEAD", "CHERRY_PICK_HEAD"].iter().any(head) || ["rebase-merge", "rebase-apply"].iter().any(folder) {
            terminal::show(
                "\nA merge, a rebase or a pick is under way. This line adds it there, and the commit that ends it \
                 keeps it.\nWhere git has none to make, as in a rebase stopped at `break`, you commit it yourself.\n\n",
            );
            terminal::show(&format!("{command} add --{written}{removed}\n"));
            return;
        }
        let add = if written.is_empty() { String::new() } else { format!("{command} add --{written} && ") };
        terminal::show("\nThis line keeps it in git, without which no other worktree has it:\n\n");
        terminal::show(&format!("{add}{command} commit{} --{written}{removed}\n", self.message()));
    }

    /// The message of the commit, as the arguments of `git commit`: what the owner did to one concept or, under a
    /// title that stays short, to several; then the records removed, and the concepts that go with the page.
    fn message(&self) -> String {
        let acts = [("accept", &self.accepted), ("decline", &self.declined)];
        let acts: Vec<_> = acts.into_iter().filter(|(_, names)| !names.is_empty()).collect();
        let named: Vec<String> = acts.iter().map(|(verb, names)| format!("{verb} {}", names.join(", "))).collect();
        let counted: Vec<String> = acts.iter().map(|(verb, names)| format!("{verb} {}", names.len())).collect();
        let title = match (self.accepted.len() + self.declined.len(), counted.as_slice()) {
            (0 | 1, _) => None,
            (_, [counted]) => Some(format!("{counted} concepts")),
            (total, counted) => Some(format!("{} of {total} concepts", counted.join(" and "))),
        };
        let argument = |mut text: String| {
            text.replace_range(..1, &text[..1].to_uppercase());
            format!(" -m {}", terminal::quoted(&text))
        };
        let named = (!named.is_empty()).then(|| named.join("; "));
        let unread = match self.unread {
            0 => None,
            1 => Some("remove a record that does not read".to_owned()),
            several => Some(format!("remove {several} records that do not read")),
        };
        let others: Vec<&str> = self.named.values().collect::<BTreeSet<_>>().into_iter().map(String::as_str).collect();
        let others = (!others.is_empty()).then(|| format!("add what the page names too: {}", others.join(", ")));
        [title, named, unread, others].into_iter().flatten().map(argument).collect()
    }
}

/// The other worktrees of the repository of a project, each as the folder of the project there.
pub fn worktrees(root: &Path) -> Vec<PathBuf> {
    let place = git(root, &["rev-parse", "--show-toplevel", "--show-prefix"]).unwrap_or_default();
    let mut lines = place.lines();
    let (here, prefix) = (lines.next().unwrap_or_default(), lines.next().unwrap_or_default());
    let listed = git(root, &["worktree", "list", "--porcelain", "-z"]).unwrap_or_default();
    let roots = listed.split("\0\0").filter_map(|worktree| {
        let mut attributes = worktree.split('\0');
        let folder = attributes.next()?.strip_prefix("worktree ").filter(|folder| *folder != here)?;
        let prunable = attributes.any(|attribute| attribute.starts_with("prunable"));
        (!prunable).then(|| path::normalize(&Path::new(folder).join(prefix)))
    });
    roots.collect()
}
