// SPDX-License-Identifier: EUPL-1.2
//! Where git keeps a repository, found without starting git.

use std::fs;
use std::path::{Path, PathBuf};

/// The folder that every worktree of a repository shares, as `git rev-parse --git-common-dir` finds it from an
/// absolute folder, which need not exist yet; none outside a repository. The nearest `.git` at or above the
/// folder is that place or, in a linked worktree and in a submodule, a file that leads there.
pub fn common(folder: &Path) -> Option<PathBuf> {
    let git = folder.ancestors().map(|above| above.join(".git")).find(|git| git.exists())?;
    let place = if git.is_dir() {
        git
    } else {
        let own = git.with_file_name(fs::read_to_string(&git).ok()?.strip_prefix("gitdir:")?.trim());
        // A linked worktree has a folder of its own, which names the common one; a submodule's is its own.
        fs::read_to_string(own.join("commondir")).map_or(own.clone(), |common| own.join(common.trim_end()))
    };
    fs::canonicalize(place).ok().filter(|place| place.is_dir())
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    /// What git answers in a folder of the test's own, with no configuration of the user's.
    fn git(home: &Path, folder: &Path, arguments: &[&str]) -> String {
        let mut command = Command::new("git");
        for (key, _) in std::env::vars_os().filter(|(key, _)| key.to_string_lossy().starts_with("GIT_")) {
            command.env_remove(key);
        }
        for who in ["AUTHOR", "COMMITTER"] {
            command.env(format!("GIT_{who}_NAME"), "Tests").env(format!("GIT_{who}_EMAIL"), "tests@example.invalid");
        }
        command.env("HOME", home).env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null");
        let output = command.arg("-C").arg(folder).args(arguments).output().unwrap();
        assert!(output.status.success(), "git {arguments:?}: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).unwrap().trim_end().to_owned()
    }

    #[test]
    fn the_common_folder_is_the_one_that_git_finds() {
        let scratch = tempfile::tempdir().unwrap();
        let at = |path: &str| scratch.path().join(path);
        let run = |folder: &str, arguments: &[&str]| git(&at("home"), &at(folder), arguments);
        for folder in ["home", "part", "whole/src/deep"] {
            fs::create_dir_all(at(folder)).unwrap();
        }
        for repository in ["part", "whole"] {
            run(repository, &["init", "-q"]);
            run(repository, &["commit", "-q", "--allow-empty", "-m", "Start"]);
        }
        let part = at("part").display().to_string();
        run("whole", &["-c", "protocol.file.allow=always", "submodule", "--quiet", "add", &part, "lib/part"]);
        run("whole", &["worktree", "add", "-q", ".worktree/inside"]);
        run("whole", &["worktree", "add", "-q", "../beside"]);
        run("whole/lib/part", &["worktree", "add", "-q", "../../../of-the-part"]);
        run("home", &["init", "-q", "--separate-git-dir", "../apart", "../whole/separate"]);
        for (folder, expected) in [
            ("whole", "whole/.git"),
            ("whole/src/deep", "whole/.git"),
            ("whole/.worktree/inside", "whole/.git"),
            ("beside", "whole/.git"),
            ("whole/lib/part", "whole/.git/modules/lib/part"),
            ("of-the-part", "whole/.git/modules/lib/part"),
            ("whole/separate", "apart"),
        ] {
            let expected = fs::canonicalize(at(expected)).unwrap();
            let found = at(folder).join(run(folder, &["rev-parse", "--git-common-dir"]));
            assert_eq!(fs::canonicalize(found).unwrap(), expected, "git, in {folder}");
            assert_eq!(common(&at(folder)), Some(expected), "{folder}");
        }
        // A folder that an edit is about to make.
        assert_eq!(common(&at("beside/new/deep")), common(&at("whole")));
    }

    #[test]
    fn where_git_keeps_no_repository_there_is_no_common_folder() {
        let scratch = tempfile::tempdir().unwrap();
        assert_eq!(common(scratch.path()), None);
        for lost in ["gitdir: ../gone\n", "nothing that git writes\n"] {
            fs::write(scratch.path().join(".git"), lost).unwrap();
            assert_eq!(common(scratch.path()), None, "{lost}");
        }
    }
}
