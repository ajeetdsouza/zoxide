use std::process::Command;

const SHELLS: &[&str] =
    &["bash", "elvish", "fish", "nushell", "posix", "powershell", "tcsh", "xonsh", "zsh"];

fn zoxide() -> Command {
    Command::new(env!("CARGO_BIN_EXE_zoxide"))
}

#[test]
fn init_accepts_valid_cmd() {
    for shell in SHELLS {
        for cmd in ["z", "cd", "_z", "my-cd"] {
            let output = zoxide().args(["init", shell, &format!("--cmd={cmd}")]).output().unwrap();
            assert!(
                output.status.success(),
                "expected {shell} init --cmd={cmd:?} to succeed, stderr: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(!output.stdout.is_empty());
            assert!(output.stderr.is_empty());
        }
    }
}

#[test]
fn init_rejects_invalid_cmd() {
    for shell in SHELLS {
        for cmd in ["", "-z", "1z", "z; echo INJECTED #", "z$(id)"] {
            let output = zoxide().args(["init", shell, &format!("--cmd={cmd}")]).output().unwrap();
            assert!(!output.status.success(), "expected {shell} init --cmd={cmd:?} to fail");
            assert!(output.stdout.is_empty(), "expected empty stdout for {shell} --cmd={cmd:?}");
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(
                stderr.contains("invalid command name"),
                "expected validation error for {shell} --cmd={cmd:?}, got: {stderr}"
            );
        }
    }
}

#[test]
fn init_no_cmd_ignores_cmd_value() {
    let output =
        zoxide().args(["init", "bash", "--no-cmd", "--cmd=z; echo INJECTED #"]).output().unwrap();
    assert!(output.status.success());
    assert!(!output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}
