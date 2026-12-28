// SPDX-License-Identifier: EUPL-1.2
//! Files: read, found as git sees them, and written whole.

use std::fs::{self, Permissions};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// The text of a file, or why it cannot be read, its path first.
pub fn read(file: &Path) -> Result<String, String> {
    fs::read_to_string(file).map_err(|error| format!("{}: {error}", file.display()))
}

/// The files below a folder as git sees them, sorted: what git ignores is left out, and so is another
/// repository or worktree that lies there.
pub fn below(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let walk = ignore::WalkBuilder::new(folder)
        .hidden(false)
        .ignore(false)
        .filter_entry(|entry| {
            entry.file_name() != ".git" && (entry.depth() == 0 || !entry.path().join(".git").exists())
        })
        .build();
    let mut files = Vec::new();
    for entry in walk {
        let entry = entry.map_err(|error| error.to_string())?;
        if entry.file_type().is_some_and(|kind| kind.is_file()) {
            files.push(entry.into_path());
        }
    }
    files.sort();
    Ok(files)
}

/// Refuses, with the reason, a file that is to change and that is reached through a link, from this folder on: what the
/// link leads to may serve others.
pub fn unlinked(folder: &Path, file: &str) -> Result<(), String> {
    let mut parts = Path::new(file).ancestors().filter(|part| !part.as_os_str().is_empty());
    parts.find(|part| folder.join(part).is_symlink()).map_or(Ok(()), |link| {
        Err(format!(
            "{} is a link, and it lacks what four-loops needs there. Put a file or a folder in its place",
            link.display()
        ))
    })
}

/// Replaces a file's content through a temporary file in its folder and a rename, so that no
/// reader ever sees it half written. The folder is made when it is missing. A file replaced keeps its
/// permissions, and a new one has those that the user's mask leaves to any file.
pub fn put(file: &Path, content: &[u8]) -> std::io::Result<()> {
    let folder = file.parent().expect("a file is in a folder");
    fs::create_dir_all(folder)?;
    let mut temporary = tempfile::Builder::new().permissions(Permissions::from_mode(0o666)).tempfile_in(folder)?;
    temporary.write_all(content)?;
    if let Ok(metadata) = fs::metadata(file) {
        temporary.as_file().set_permissions(metadata.permissions())?;
    }
    temporary.persist(file)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_below_a_folder_are_those_that_git_sees() {
        let folder = tempfile::tempdir().unwrap();
        // A folder `.git` is all that makes a repository for whoever reads its tree.
        for file in [".git/HEAD", "src/b.rs", "src/a/.hidden", "src/built/x", "src/other/.git/HEAD", "src/other/c.rs"] {
            let file = folder.path().join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "").unwrap();
        }
        fs::write(folder.path().join(".gitignore"), "built/\n").unwrap();
        fs::write(folder.path().join("src/.ignore"), "*\n").unwrap();
        let src = folder.path().join("src");
        let found = below(&src).unwrap();
        let found: Vec<_> = found.iter().map(|file| file.strip_prefix(&src).unwrap().to_str().unwrap()).collect();
        assert_eq!(found, [".ignore", "a/.hidden", "b.rs"]);
        assert!(below(&folder.path().join("absent")).is_err());
    }

    #[test]
    fn a_file_that_cannot_be_read_is_named() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("CONCEPT.md");
        fs::write(&file, [0xff, 0xfe]).unwrap();
        assert!(read(&file).unwrap_err().starts_with(&file.display().to_string()));
        fs::write(&file, "# Run\n").unwrap();
        assert_eq!(read(&file).unwrap(), "# Run\n");
    }

    #[test]
    fn a_file_put_holds_the_content_alone_and_leaves_nothing_beside_it() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("made/a.md");
        put(&file, b"a longer text").unwrap();
        put(&file, b"short").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"short");
        assert_eq!(fs::read_dir(folder.path().join("made")).unwrap().count(), 1);
    }

    #[test]
    fn a_new_file_has_the_permissions_of_any_other() {
        let folder = tempfile::tempdir().unwrap();
        let (file, other) = (folder.path().join("a.md"), folder.path().join("b.md"));
        put(&file, b"new").unwrap();
        fs::write(&other, "new").unwrap();
        let mode = |file: &Path| fs::metadata(file).unwrap().permissions().mode();
        assert_eq!(mode(&file), mode(&other));
    }

    #[test]
    fn a_file_replaced_keeps_its_permissions() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("a.sh");
        fs::write(&file, "old").unwrap();
        fs::set_permissions(&file, Permissions::from_mode(0o750)).unwrap();
        put(&file, b"new").unwrap();
        assert_eq!(fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o750);
    }
}
