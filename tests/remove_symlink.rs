#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;

use assert_cmd::Command;
use tempfile::tempdir;

#[test]
fn remove_via_symlink_with_resolve_symlinks() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let data = root.join("db");
    let target = root.join("target");
    let alias = root.join("alias");
    fs::create_dir(&data).unwrap();
    fs::create_dir(&target).unwrap();
    symlink(&target, &alias).unwrap();

    let zoxide = |args: &[&str]| {
        let mut cmd = Command::cargo_bin("zoxide").unwrap();
        cmd.env("_ZO_DATA_DIR", &data)
            .env("_ZO_RESOLVE_SYMLINKS", "1")
            .env("_ZO_EXCLUDE_DIRS", "")
            .args(args);
        cmd
    };

    zoxide(&["add", alias.to_str().unwrap()]).assert().success();
    let out = zoxide(&["query", "--list"]).output().unwrap();
    assert_eq!(String::from_utf8(out.stdout).unwrap().trim(), target.to_str().unwrap());

    zoxide(&["remove", alias.to_str().unwrap()]).assert().success();
    let out = zoxide(&["query", "--list"]).output().unwrap();
    assert!(String::from_utf8(out.stdout).unwrap().trim().is_empty());
}
