//! Test the shell integration emitted by `zoxide init`.
#![cfg(feature = "nix-dev")]

use assert_cmd::Command;

#[test]
fn bash_previous_directory_with_nounset() {
    let source = r#"
        set -eu
        eval "$("$1" init bash --hook none)"
        unset OLDPWD
        z - && exit 99
        [[ $? -eq 1 ]]
        OLDPWD=
        z - && exit 99
        [[ $? -eq 1 ]]
        cd -- "$2"
        cd -- home
        z -
        [[ $PWD == "$2" ]]
    "#;
    let tempdir = tempfile::tempdir().unwrap();
    let path = tempdir.path().canonicalize().unwrap();
    std::fs::create_dir(path.join("home")).unwrap();

    Command::new("bash")
        .env_remove("BASH_ENV")
        .env("_ZO_ECHO", "0")
        .args(["--noprofile", "--norc", "-c", source, "bash", env!("CARGO_BIN_EXE_zoxide")])
        .arg(path)
        .assert()
        .success()
        .stdout("")
        .stderr("zoxide: $OLDPWD is not set\nzoxide: $OLDPWD is not set\n");
}
