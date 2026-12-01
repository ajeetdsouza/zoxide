//! Shell `z` must tolerate a trailing CR from `zoxide query`, and must not
//! mistake that for part of the path.
//!
//! WSL interop and some ptys turn zoxide's newline into CRLF. Command
//! substitution keeps the CR. Stripping must remove only that one CR, must
//! still `cd` when the output is a normal LF line (including names that end in
//! `r` or have trailing spaces), and must not `cd` when the query fails.
//!
//! <https://github.com/ajeetdsouza/zoxide/issues/990>
//! <https://github.com/ajeetdsouza/zoxide/issues/592>

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use assert_cmd::cargo::cargo_bin;

#[derive(Clone, Copy, Debug)]
enum Case {
    /// Query prints `path\r\n` and exits 0.
    Crlf,
    /// Query prints `path\n` for a name ending in `r` plus a trailing space.
    Lf,
    /// Query exits 1. `z` must stay put.
    Fail,
}

#[derive(Clone, Copy)]
enum Invoke {
    Bash,
    Dash,
    Zsh,
    Fish,
    Tcsh,
    Elvish,
    Nushell,
}

struct Spec {
    name: &'static str,
    bin: &'static str,
    init_shell: &'static str,
    /// Extra args after `init <shell>`.
    init_args: &'static [&'static str],
    invoke: Invoke,
}

const SPECS: &[Spec] = &[
    Spec {
        name: "bash",
        bin: "bash",
        init_shell: "bash",
        init_args: &["--hook", "none"],
        invoke: Invoke::Bash,
    },
    Spec {
        name: "posix",
        bin: "dash",
        init_shell: "posix",
        init_args: &["--hook", "none"],
        invoke: Invoke::Dash,
    },
    Spec {
        name: "zsh",
        bin: "zsh",
        init_shell: "zsh",
        init_args: &["--hook", "none"],
        invoke: Invoke::Zsh,
    },
    Spec {
        name: "fish",
        bin: "fish",
        init_shell: "fish",
        init_args: &["--hook", "none"],
        invoke: Invoke::Fish,
    },
    // These three are in shell.nix. Skip the test body when the binary is
    // absent.
    Spec {
        name: "tcsh",
        bin: "tcsh",
        init_shell: "tcsh",
        init_args: &["--hook", "none"],
        invoke: Invoke::Tcsh,
    },
    Spec {
        name: "elvish",
        bin: "elvish",
        init_shell: "elvish",
        init_args: &["--hook", "none", "--no-cmd"],
        invoke: Invoke::Elvish,
    },
    Spec {
        name: "nushell",
        bin: "nu",
        init_shell: "nushell",
        init_args: &["--hook", "none"],
        invoke: Invoke::Nushell,
    },
];

struct Fixture {
    _root: tempfile::TempDir,
    root: PathBuf,
    bin: PathBuf,
    start: PathBuf,
    home: PathBuf,
    /// Directory whose name contains a space. Used by the CRLF case.
    crlf_dest: PathBuf,
    /// Name ends in `r` and has a trailing space. Used by the LF case.
    lf_dest: PathBuf,
    /// Existing directory a failed query prints. `z` must not enter it.
    wrong: PathBuf,
    marker: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let root_dir = tempfile::tempdir().unwrap();
        let root = root_dir.path().to_path_buf();
        let bin = root.join("bin");
        let start = root.join("start");
        let home = root.join("home");
        let crlf_dest = root.join("my dest");
        let lf_dest = root.join("folder r ");
        let marker = root.join("pwd-after");
        let wrong = root.join("wrong");
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(&start).unwrap();
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&crlf_dest).unwrap();
        fs::create_dir_all(&lf_dest).unwrap();
        fs::create_dir_all(&wrong).unwrap();

        let mock = bin.join("zoxide");
        let script = "#!/bin/sh\n\
if [ \"$1\" = query ]; then\n\
    if [ \"$ZOXIDE_MODE\" = fail ]; then\n\
        printf '%s\\n' \"$ZOXIDE_WRONG\"\n\
        echo boom >&2\n\
        exit 1\n\
    fi\n\
    if [ \"$ZOXIDE_MODE\" = crlf ]; then\n\
        printf '%s\\r\\n' \"$ZOXIDE_DEST\"\n\
    else\n\
        printf '%s\\n' \"$ZOXIDE_DEST\"\n\
    fi\n\
    exit 0\n\
fi\n\
exit 0\n";
        fs::write(&mock, script).unwrap();
        fs::set_permissions(&mock, fs::Permissions::from_mode(0o755)).unwrap();

        Self { _root: root_dir, root, bin, start, home, crlf_dest, lf_dest, wrong, marker }
    }

    fn path_env(&self) -> String {
        let rest = std::env::var("PATH").unwrap_or_default();
        format!("{}:{rest}", self.bin.display())
    }

    fn init(&self, spec: &Spec) -> String {
        let mut cmd = Command::new(cargo_bin("zoxide"));
        cmd.arg("init").arg(spec.init_shell).args(spec.init_args);
        let output = cmd.output().unwrap();
        assert!(
            output.status.success(),
            "zoxide init {} failed: {}",
            spec.init_shell,
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    fn dest(&self, case: Case) -> &Path {
        match case {
            Case::Crlf => &self.crlf_dest,
            Case::Lf => &self.lf_dest,
            Case::Fail => &self.start,
        }
    }

    fn mode(&self, case: Case) -> (&'static str, &Path) {
        match case {
            Case::Crlf => ("crlf", self.crlf_dest.as_path()),
            Case::Lf => ("lf", self.lf_dest.as_path()),
            Case::Fail => ("fail", self.wrong.as_path()),
        }
    }
}

fn have(bin: &str) -> bool {
    Command::new("sh")
        .args(["-c", &format!("command -v {bin} >/dev/null")])
        .status()
        .is_ok_and(|status| status.success())
}

fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

fn read_marker(path: &Path) -> Result<PathBuf, String> {
    let bytes = fs::read(path).map_err(|err| format!("pwd marker missing: {err}"))?;
    let mut bytes = bytes;
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
    }
    let text = String::from_utf8(bytes).map_err(|err| format!("pwd marker is not utf-8: {err}"))?;
    if text.is_empty() {
        return Err("pwd marker was empty".to_string());
    }
    Ok(PathBuf::from(text))
}

fn same_dir(got: &Path, expected: &Path) -> bool {
    match (got.canonicalize(), expected.canonicalize()) {
        (Ok(got), Ok(expected)) => got == expected,
        _ => false,
    }
}

fn run_one(spec: &Spec, fixture: &Fixture, case: Case) -> Result<(), String> {
    let _ = fs::remove_file(&fixture.marker);
    let init = fixture.init(spec);
    let init_path = fixture.root.join(format!("init.{}", spec.name));
    fs::write(&init_path, init).map_err(|err| err.to_string())?;

    let start_q = shell_quote(&fixture.start.to_string_lossy());
    let marker_q = shell_quote(&fixture.marker.to_string_lossy());
    let init_q = shell_quote(&init_path.to_string_lossy());
    let (mode, dest) = fixture.mode(case);

    let mut cmd = match spec.invoke {
        Invoke::Bash => {
            let script = format!(". {init_q}\ncd {start_q}\nz query-me\npwd -P > {marker_q}\n");
            let path = fixture.root.join("run.sh");
            fs::write(&path, script).map_err(|err| err.to_string())?;
            let mut cmd = Command::new("bash");
            cmd.args(["--noprofile", "--norc", path.to_str().unwrap()]);
            cmd
        }
        Invoke::Dash => {
            let script = format!(". {init_q}\ncd {start_q}\nz query-me\npwd -P > {marker_q}\n");
            let path = fixture.root.join("run.sh");
            fs::write(&path, script).map_err(|err| err.to_string())?;
            let mut cmd = Command::new("dash");
            cmd.arg(path);
            cmd
        }
        Invoke::Zsh => {
            let script = format!(". {init_q}\ncd {start_q}\nz query-me\npwd -P > {marker_q}\n");
            let path = fixture.root.join("run.zsh");
            fs::write(&path, script).map_err(|err| err.to_string())?;
            let mut cmd = Command::new("zsh");
            cmd.args(["--no-globalrcs", "--no-rcs", path.to_str().unwrap()]);
            cmd
        }
        Invoke::Fish => {
            let script =
                format!("source {init_q}\ncd {start_q}\nz query-me\npwd -P > {marker_q}\n");
            let path = fixture.root.join("run.fish");
            fs::write(&path, script).map_err(|err| err.to_string())?;
            let mut cmd = Command::new("fish");
            cmd.args(["--no-config", "--private", path.to_str().unwrap()]);
            cmd
        }
        Invoke::Tcsh => {
            let script = format!("source {init_q}\ncd {start_q}\nz query-me\npwd > {marker_q}\n");
            let path = fixture.root.join("run.tcsh");
            fs::write(&path, script).map_err(|err| err.to_string())?;
            let mut cmd = Command::new("tcsh");
            cmd.args(["-f", path.to_str().unwrap()]);
            cmd
        }
        Invoke::Elvish => {
            // `edit:*` only exists in the interactive editor. Drop those lines
            // so the script can define `__zoxide_z` and run it.
            let init = fs::read_to_string(&init_path).map_err(|err| err.to_string())?;
            let init = init
                .lines()
                .filter(|line| !line.trim_start().starts_with("edit:"))
                .collect::<Vec<_>>()
                .join("\n");
            let script = format!(
                "{init}\ncd {start_q}\ntry {{\n    __zoxide_z query-me\n}} catch {{\n}}\npwd > {marker_q}\n",
            );
            let path = fixture.root.join("run.elv");
            fs::write(&path, script).map_err(|err| err.to_string())?;
            let mut cmd = Command::new("elvish");
            cmd.args([path.to_str().unwrap(), "-norc"]);
            cmd
        }
        Invoke::Nushell => {
            let script = format!(
                "source {init_q}\ncd {start_q}\ntry {{ z query-me }} catch {{ }}\npwd | save --force {marker_q}\n"
            );
            let path = fixture.root.join("run.nu");
            fs::write(&path, script).map_err(|err| err.to_string())?;
            let mut cmd = Command::new("nu");
            cmd.args(["--no-config-file", path.to_str().unwrap()]);
            cmd
        }
    };

    let output = cmd
        .env("PATH", fixture.path_env())
        .env("HOME", &fixture.home)
        .env("ZOXIDE_MODE", mode)
        .env("ZOXIDE_DEST", dest)
        .env("ZOXIDE_WRONG", &fixture.wrong)
        .env_remove("_ZO_ECHO")
        .env_remove("_ZO_DOCTOR")
        .env_remove("_ZO_RESOLVE_SYMLINKS")
        .output()
        .map_err(|err| format!("failed to spawn {}: {err}", spec.bin))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let got = read_marker(&fixture.marker).map_err(|err| {
        format!("{err}\nexit={:?}\nstdout:\n{stdout}\nstderr:\n{stderr}", output.status.code())
    })?;
    let expected = fixture.dest(case);
    if same_dir(&got, expected) {
        Ok(())
    } else {
        Err(format!(
            "pwd={got:?} expected={expected:?}\nexit={:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
            output.status.code()
        ))
    }
}

fn run_case(case: Case) {
    let mut errors = Vec::new();
    let mut ran = 0usize;
    for spec in SPECS {
        if !have(spec.bin) {
            eprintln!("skipping {}: {} is not installed", spec.name, spec.bin);
            continue;
        }
        ran += 1;
        let fixture = Fixture::new();
        if let Err(err) = run_one(spec, &fixture, case) {
            errors.push(format!("{}: {err}", spec.name));
        }
    }
    assert!(ran > 0, "no shells from shell.nix were installed");
    assert!(
        errors.is_empty(),
        "{case:?} failed for {} shell(s):\n\n{}",
        errors.len(),
        errors.join("\n\n")
    );
}

#[test]
fn crlf_query_enters_directory() {
    run_case(Case::Crlf);
}

#[test]
fn lf_query_keeps_trailing_space_and_final_r() {
    run_case(Case::Lf);
}

#[test]
fn failed_query_does_not_cd() {
    run_case(Case::Fail);
}
