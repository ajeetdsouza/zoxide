use std::env;
use std::ffi::OsString;
use std::path::PathBuf;

use anyhow::{Context, Result, ensure};
use glob::Pattern;

use crate::db::Rank;

pub fn data_dir() -> Result<PathBuf> {
    data_dir_from(data_local_dir)
}

/// Finds the directory where older versions of zoxide stored the database.
pub fn data_dir_legacy() -> Result<PathBuf> {
    data_dir_from(dirs::data_local_dir)
}

/// Finds the zoxide data directory under the base directory from `base_dir`.
fn data_dir_from(base_dir: fn() -> Option<PathBuf>) -> Result<PathBuf> {
    let dir = match env::var_os("_ZO_DATA_DIR") {
        Some(path) => PathBuf::from(path),
        None => base_dir()
            .context("could not find data directory, please set _ZO_DATA_DIR manually")?
            .join("zoxide"),
    };

    ensure!(dir.is_absolute(), "_ZO_DATA_DIR must be an absolute path");
    Ok(dir)
}

/// Finds the base directory for user data, using XDG paths on macOS too.
fn data_local_dir() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|dir| dir.is_absolute())
            .or_else(|| dirs::home_dir().map(|home| home.join(".local/share")))
    } else {
        dirs::data_local_dir()
    }
}

pub fn echo() -> bool {
    env::var_os("_ZO_ECHO").is_some_and(|var| var == "1")
}

pub fn exclude_dirs() -> Result<Vec<Pattern>> {
    match env::var_os("_ZO_EXCLUDE_DIRS") {
        Some(paths) => env::split_paths(&paths)
            .filter(|path| !path.as_os_str().is_empty())
            .map(|path| {
                let pattern = path.to_str().context("invalid unicode in _ZO_EXCLUDE_DIRS")?;
                Pattern::new(pattern)
                    .with_context(|| format!("invalid glob in _ZO_EXCLUDE_DIRS: {pattern}"))
            })
            .collect(),
        None => {
            let pattern = (|| {
                let home = dirs::home_dir()?;
                let home = Pattern::escape(home.to_str()?);
                Pattern::new(&home).ok()
            })();
            Ok(pattern.into_iter().collect())
        }
    }
}

pub fn fzf_opts() -> Option<OsString> {
    env::var_os("_ZO_FZF_OPTS")
}

pub fn maxage() -> Result<Rank> {
    env::var_os("_ZO_MAXAGE").map_or(Ok(10_000.0), |maxage| {
        let maxage = maxage.to_str().context("invalid unicode in _ZO_MAXAGE")?;
        let maxage = maxage
            .parse::<u32>()
            .with_context(|| format!("unable to parse _ZO_MAXAGE as integer: {maxage}"))?;
        Ok(maxage as Rank)
    })
}

pub fn resolve_symlinks() -> bool {
    env::var_os("_ZO_RESOLVE_SYMLINKS").is_some_and(|var| var == "1")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclude_dirs_skips_empty_entries() {
        let previous = env::var_os("_ZO_EXCLUDE_DIRS");

        unsafe { env::set_var("_ZO_EXCLUDE_DIRS", "") };
        assert!(exclude_dirs().unwrap().is_empty());

        let paths = env::join_paths(["foo", "", "bar", ""]).unwrap();
        unsafe { env::set_var("_ZO_EXCLUDE_DIRS", paths) };
        let patterns: Vec<_> =
            exclude_dirs().unwrap().iter().map(|pattern| pattern.as_str().to_owned()).collect();
        assert_eq!(patterns, ["foo", "bar"]);

        unsafe {
            match previous {
                Some(previous) => env::set_var("_ZO_EXCLUDE_DIRS", previous),
                None => env::remove_var("_ZO_EXCLUDE_DIRS"),
            }
        }
    }
}
