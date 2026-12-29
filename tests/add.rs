use std::fs;

use assert_cmd::cargo::cargo_bin_cmd;

#[test]
fn non_finite_scores_leave_the_database_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let add = || {
        let mut cmd = cargo_bin_cmd!("zoxide");
        cmd.env("_ZO_DATA_DIR", &data)
            .env_remove("_ZO_EXCLUDE_DIRS")
            .env_remove("_ZO_MAXAGE")
            .arg("add");
        cmd
    };

    add().arg(dir.path()).assert().success();
    let path = data.join("db.txt");
    let before = fs::read(&path).unwrap();
    assert!(!before.is_empty());
    for score in ["inf", "NaN", "1e999", "-inf"] {
        add().arg(format!("--score={score}")).arg(&data).assert().failure();
        assert_eq!(fs::read(&path).unwrap(), before);
    }
}
