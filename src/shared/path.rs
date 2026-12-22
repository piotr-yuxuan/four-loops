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
}
