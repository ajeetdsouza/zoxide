use assert_cmd::cargo::cargo_bin_cmd;

#[test]
fn increment_missing_directory() {
    let data_dir = tempfile::tempdir().unwrap();
    let path = data_dir.path().join("missing");
    let edit = |action: &str| {
        let mut cmd = cargo_bin_cmd!("zoxide");
        cmd.env("_ZO_DATA_DIR", data_dir.path())
            .env_remove("_ZO_EXCLUDE_DIRS")
            .args(["edit", action]);
        cmd
    };

    let mut increment = edit("increment");
    increment.arg(&path);
    increment.assert().failure().stderr(format!("zoxide: not a directory: {}\n", path.display()));
    edit("reload").assert().success().stdout("");

    std::fs::create_dir(&path).unwrap();
    increment.assert().success();
    std::fs::remove_dir(&path).unwrap();
    increment.assert().success().stdout(format!("   8.0\t{}\0", path.display()));
}
