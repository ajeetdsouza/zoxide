use std::fs;
use std::process::Command;

#[test]
fn finds_unvisited_child_of_ranked_directory() {
    let temp = tempfile::tempdir().unwrap();
    let data = temp.path().join("data");
    let parent = temp.path().join("Development");
    let child = parent.join("project");
    fs::create_dir_all(&child).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_zoxide"))
            .env("_ZO_DATA_DIR", &data)
            .args(args)
            .output()
            .unwrap()
    };
    assert!(run(&["add", parent.to_str().unwrap()]).status.success());
    let result = run(&["query", "dev/project"]);
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    assert_eq!(String::from_utf8(result.stdout).unwrap().trim(), child.to_str().unwrap());
    assert!(!run(&["query", "dev/missing"]).status.success());
    assert!(!run(&["query", "dev/../data"]).status.success());
}
