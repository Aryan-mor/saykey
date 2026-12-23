//! Carries the files of installs made under the app's former name, Saykey, over to Sayra.

use std::fs;
use std::path::{Path, PathBuf};

/// Moves `old` to `new` if only `old` holds anything, and returns the folder to use: `old` when the
/// move fails (the former app may still have it open), so settings and models are never left behind.
pub fn adopt_dir(old: &Path, new: PathBuf) -> PathBuf {
    if !old.is_dir() {
        return new;
    }
    // Only removes an empty folder; anything already in `new` wins over the old files.
    if new.exists() && fs::remove_dir(&new).is_err() {
        return new;
    }
    let moved = new
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::rename(old, &new));
    if moved.is_ok() { new } else { old.to_path_buf() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir_with_file(root: &Path, name: &str) -> PathBuf {
        let dir = root.join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("settings.json"), name).unwrap();
        dir
    }

    fn content(dir: &Path) -> String {
        fs::read_to_string(dir.join("settings.json")).unwrap()
    }

    #[test]
    fn moves_the_old_folder_when_there_is_no_new_one() {
        let root = tempfile::tempdir().unwrap();
        let old = dir_with_file(root.path(), "old");
        let used = adopt_dir(&old, root.path().join("parent").join("new"));
        assert_eq!(content(&used), "old");
        assert!(!old.exists());
    }

    #[test]
    fn replaces_an_empty_new_folder() {
        let root = tempfile::tempdir().unwrap();
        let old = dir_with_file(root.path(), "old");
        let new = root.path().join("new");
        fs::create_dir(&new).unwrap();
        assert_eq!(content(&adopt_dir(&old, new)), "old");
    }

    #[test]
    fn keeps_a_new_folder_that_is_in_use() {
        let root = tempfile::tempdir().unwrap();
        let old = dir_with_file(root.path(), "old");
        let new = dir_with_file(root.path(), "new");
        assert_eq!(content(&adopt_dir(&old, new)), "new");
        assert_eq!(content(&old), "old");
    }

    #[test]
    fn names_the_new_folder_on_a_fresh_install() {
        let root = tempfile::tempdir().unwrap();
        let new = root.path().join("new");
        assert_eq!(adopt_dir(&root.path().join("old"), new.clone()), new);
    }
}
