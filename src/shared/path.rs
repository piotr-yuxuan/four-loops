// SPDX-License-Identifier: EUPL-1.2
//! Paths, read without touching the disk.

use std::path::{Component, Path, PathBuf};

/// A path with `.` and `..` resolved without touching the file system.
pub fn normalize(path: &Path) -> PathBuf {
    let mut normal = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normal.pop();
            }
            other => normal.push(other),
        }
    }
    normal
}

/// The path of a file below a folder, from that folder and with `/`, as messages and settings write it.
pub fn relative(folder: &Path, file: &Path) -> String {
    let parts = file.strip_prefix(folder).unwrap_or(file).components();
    parts.map(|part| part.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dots_are_resolved_without_the_disk() {
        for (path, normal) in
            [("/p/./src/../run", "/p/run"), ("/nowhere/a/b/../..", "/nowhere"), ("src/run", "src/run")]
        {
            assert_eq!(normalize(Path::new(path)), Path::new(normal), "{path}");
        }
    }

    #[test]
    fn a_path_is_told_from_its_folder() {
        assert_eq!(relative(Path::new("/p (1)"), Path::new("/p (1)/src/run/CONCEPT.md")), "src/run/CONCEPT.md");
        assert_eq!(relative(Path::new("/p"), Path::new("/p")), "");
    }
}
