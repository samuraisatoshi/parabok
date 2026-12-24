// A commit is found by the variant line in its message. obsidian-vault/12-Scope-Docs/CD-PRBK-24-promote-so-da-fronteira.md
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use parabok_domain::GitPort;
use parabok_store::GitProcess;

fn work(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/parabok-tests")
        .join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let status = Command::new("git")
        .arg("-C")
        .arg(&dir)
        .args(["init", "-q", "."])
        .status()
        .unwrap();
    assert!(status.success());
    dir
}

fn commit(dir: &Path, file: &str, message: &str) {
    fs::write(dir.join(file), message).unwrap();
    GitProcess
        .commit_paths(dir, &[file.to_string()], message, "agent")
        .unwrap();
}

#[test]
fn an_unborn_head_finds_nothing() {
    let dir = work("git-find-unborn");
    assert_eq!(GitProcess.find_commit(&dir, "variant abc").unwrap(), None);
}

#[test]
fn the_variant_line_finds_its_commit() {
    let dir = work("git-find-line");
    commit(&dir, "one", "first claim\n\nvariant aaaa1111\n");
    commit(&dir, "two", "second claim\n\nvariant bbbb2222\n");
    let found = GitProcess.find_commit(&dir, "variant aaaa1111").unwrap();
    let head = Command::new("git")
        .arg("-C")
        .arg(&dir)
        .args(["rev-parse", "HEAD~1"])
        .output()
        .unwrap();
    let expected = String::from_utf8_lossy(&head.stdout).trim().to_string();
    assert_eq!(found, Some(expected));
}

#[test]
fn only_a_whole_line_matches_and_regex_characters_are_plain() {
    let dir = work("git-find-whole");
    commit(
        &dir,
        "one",
        "see variant aaaa1111 for more\n\nvariant aaaa11112\n",
    );
    assert_eq!(
        GitProcess.find_commit(&dir, "variant aaaa1111").unwrap(),
        None
    );
    assert_eq!(
        GitProcess.find_commit(&dir, "variant aaaa1111.").unwrap(),
        None
    );
    assert!(
        GitProcess
            .find_commit(&dir, "variant aaaa11112")
            .unwrap()
            .is_some()
    );
}
