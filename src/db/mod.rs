mod dir;
mod stream;

use std::borrow::Cow;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::{fs, io};

use anyhow::{Context, Result, bail};
use bincode::Options;
use glob::Pattern;

pub use crate::db::dir::{Dir, Epoch, Rank};
pub use crate::db::stream::{StreamOptions, stream};
use crate::{config, util};

/// Width of the timestamp and rank columns.
const COL_WIDTH: usize = 10;
/// The smallest rank the database file can hold.
const MIN_RANK: Rank = 0.01;
/// The largest rank the database file can hold.
const MAX_RANK: Rank = 9_999_999.99;
/// The byte order mark that some editors write at the start of UTF-8 files.
const UTF8_BOM: &[u8] = "\u{FEFF}".as_bytes();
/// Characters that the line-based database file cannot hold in a path.
const NEWLINE_CHARS: &[char] = &['\n', '\r'];

/// The directory entries, borrowing their paths from the file bytes.
pub struct Database<'a> {
    path: PathBuf,
    dirs: Vec<Dir<'a>>,
    dirty: bool,
    exclude_dirs: Vec<Pattern>,
}

/// Runs `f` on the database, then saves it if `f` succeeded and changed it.
pub fn with<R>(f: impl FnOnce(&mut Database<'_>) -> Result<R>) -> Result<R> {
    let data_dir = config::data_dir()?;
    let data_dir_legacy = config::data_dir_legacy()?;
    let exclude_dirs = config::exclude_dirs()?;
    with_config(data_dir, data_dir_legacy, exclude_dirs, f)
}

/// Runs `f` on the database in `data_dir`, then saves it like [`with`].
pub fn with_config<R>(
    data_dir: impl AsRef<Path>,
    data_dir_legacy: impl AsRef<Path>,
    exclude_dirs: Vec<Pattern>,
    f: impl FnOnce(&mut Database<'_>) -> Result<R>,
) -> Result<R> {
    let data_dir = data_dir.as_ref();
    let path = data_dir.join("db.txt");
    let path = fs::canonicalize(&path).unwrap_or(path);
    let path_legacy = data_dir_legacy.as_ref().join("db.zo");

    let bytes = read(&path)?;
    if bytes.is_none() {
        fs::create_dir_all(data_dir)
            .with_context(|| format!("unable to create data directory: {}", data_dir.display()))?;
    }

    let mut db = match &bytes {
        Some(bytes) => {
            let dirs = Database::deserialize(bytes)
                .with_context(|| format!("could not parse database: {}", path.display()))?;
            Database { path, dirs, dirty: false, exclude_dirs }
        }
        None if let Some(bytes_legacy) = read(&path_legacy)? => {
            _ = writeln!(
                io::stderr(),
                "zoxide: migrating database to the new format\n  from: {}\n  to:   {}",
                path_legacy.display(),
                path.display()
            );

            let dirs = Database::deserialize_legacy(&bytes_legacy)
                .with_context(|| format!("could not parse database: {}", path_legacy.display()))?;
            let mut db = Database { path, dirs: Vec::new(), dirty: false, exclude_dirs };
            for dir in dirs {
                db.add_unchecked(dir.path, dir.rank, dir.last_accessed);
            }
            db.save()?;

            if let Err(e) = fs::remove_file(&path_legacy) {
                _ = writeln!(
                    io::stderr(),
                    "zoxide: could not remove legacy database: {}: {e}",
                    path_legacy.display()
                );
            }
            db
        }
        None => Database { path, dirs: Vec::new(), dirty: false, exclude_dirs },
    };

    let value = f(&mut db)?;
    db.save()?;
    Ok(value)
}

/// Reads the file at `path`, or returns `None` if it does not exist.
fn read(path: &Path) -> Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => {
            Err(e).with_context(|| format!("could not read from database: {}", path.display()))
        }
    }
}

impl<'a> Database<'a> {
    pub fn save(&mut self) -> Result<()> {
        // Only write to disk if the database is modified.
        if !self.dirty {
            return Ok(());
        }

        let bytes = Self::serialize(&self.dirs)?;
        util::write(&self.path, bytes).context("could not write to database")?;
        self.dirty = false;

        Ok(())
    }

    /// Increments the rank of a directory, or creates it if it does not exist.
    pub fn add(
        &mut self,
        path: impl AsRef<str> + Into<String>,
        by: Rank,
        now: Epoch,
    ) -> Result<()> {
        if self.is_excluded(path.as_ref()) {
            self.remove(path);
            return Ok(());
        }
        if !Path::new(path.as_ref()).is_dir() {
            bail!("not a directory: {}", path.as_ref());
        }

        match self.dirs.iter().position(|dir| dir.path == path.as_ref()) {
            Some(idx) => {
                let dir = &mut self.dirs[idx];
                dir.rank = (dir.rank + by).max(0.0);
                self.dirty = true;
            }
            None => self.add_unchecked(path, by.max(0.0), now),
        }
        Ok(())
    }

    /// Creates a new directory. This will create a duplicate entry if this
    /// directory is already in the database, it is expected that the user
    /// either does a check before calling this, or calls `dedup()`
    /// afterward.
    pub fn add_unchecked(&mut self, path: impl AsRef<str> + Into<String>, rank: Rank, now: Epoch) {
        if self.is_excluded(path.as_ref()) {
            return;
        }

        self.dirs.push(Dir { path: path.into().into(), rank, last_accessed: now });
        self.dirty = true;
    }

    /// Increments the rank and updates the last_accessed of a directory, or
    /// creates it if it does not exist.
    pub fn add_update(
        &mut self,
        path: impl AsRef<str> + Into<String>,
        by: Rank,
        now: Epoch,
    ) -> Result<()> {
        if self.is_excluded(path.as_ref()) {
            self.remove(path);
            return Ok(());
        }
        if !Path::new(path.as_ref()).is_dir() {
            bail!("not a directory: {}", path.as_ref());
        }

        match self.dirs.iter().position(|dir| dir.path == path.as_ref()) {
            Some(idx) => {
                let dir = &mut self.dirs[idx];
                dir.rank = (dir.rank + by).max(0.0);
                dir.last_accessed = now;
                self.dirty = true;
            }
            None => self.add_unchecked(path, by.max(0.0), now),
        }
        Ok(())
    }

    /// Removes the directory with `path` from the store. This does not preserve
    /// ordering.
    pub fn remove(&mut self, path: impl AsRef<str>) -> bool {
        match self.dirs.iter().position(|dir| dir.path == path.as_ref()) {
            Some(idx) => {
                self.swap_remove(idx);
                true
            }
            None => false,
        }
    }

    pub fn swap_remove(&mut self, idx: usize) {
        self.dirs.swap_remove(idx);
        self.dirty = true;
    }

    pub fn age(&mut self, max_age: Rank) {
        // A non-finite rank makes the total non-finite too, which scales
        // every other rank to zero or NaN. Drop those entries instead.
        let len_before = self.dirs.len();
        self.dirs.retain(|dir| dir.rank.is_finite());
        if self.dirs.len() != len_before {
            self.dirty = true;
        }

        // Sum relative to the largest rank, so the total cannot overflow.
        let max_rank = self.dirs.iter().map(|dir| dir.rank).fold(0.0, Rank::max);
        let relative_total = self.dirs.iter().map(|dir| dir.rank / max_rank).sum::<Rank>();
        if relative_total * max_rank > max_age {
            let scale = 0.9 * max_age / relative_total;
            for idx in (0..self.dirs.len()).rev() {
                let dir = &mut self.dirs[idx];
                dir.rank = dir.rank / max_rank * scale;
                if dir.rank < 1.0 {
                    self.dirs.swap_remove(idx);
                }
            }
            self.dirty = true;
        }
    }

    pub fn dedup(&mut self) {
        // Sort by path, so that equal paths are next to each other.
        self.sort_by_path();

        for idx in (1..self.dirs.len()).rev() {
            // Check if curr_dir and next_dir have equal paths.
            let curr_dir = &self.dirs[idx];
            let next_dir = &self.dirs[idx - 1];
            if next_dir.path != curr_dir.path {
                continue;
            }

            // Merge curr_dir's rank and last_accessed into next_dir.
            let rank = curr_dir.rank;
            let last_accessed = curr_dir.last_accessed;
            let next_dir = &mut self.dirs[idx - 1];
            next_dir.last_accessed = next_dir.last_accessed.max(last_accessed);
            next_dir.rank += rank;

            // Delete curr_dir.
            self.dirs.swap_remove(idx);
        }
    }

    pub fn sort_by_path(&mut self) {
        self.dirs.sort_unstable_by(|dir1, dir2| dir1.path.cmp(&dir2.path));
        self.dirty = true;
    }

    pub fn sort_by_score(&mut self, now: Epoch) {
        self.dirs.sort_unstable_by(|dir1, dir2| dir1.score(now).total_cmp(&dir2.score(now)));
        self.dirty = true;
    }

    pub fn dirty(&self) -> bool {
        self.dirty
    }

    pub fn dirs(&self) -> &[Dir<'a>] {
        &self.dirs
    }

    /// Reports whether `path` contains a newline or matches an excluded glob.
    fn is_excluded(&self, path: &str) -> bool {
        path.contains(NEWLINE_CHARS) || self.exclude_dirs.iter().any(|glob| glob.matches(path))
    }

    fn serialize(dirs: &[Dir<'_>]) -> Result<Vec<u8>> {
        // timestamp + tab + rank + tab + path + newline.
        let size_hint: usize =
            dirs.iter().map(|dir| COL_WIDTH + 1 + COL_WIDTH + 1 + dir.path.len() + 1).sum();
        let mut buffer = Vec::with_capacity(size_hint);

        for dir in dirs {
            let rank = dir.rank.clamp(MIN_RANK, MAX_RANK);
            writeln!(
                buffer,
                "{:0COL_WIDTH$}\t{rank:0COL_WIDTH$.2}\t{}",
                dir.last_accessed, dir.path
            )
            .context("could not serialize database")?;
        }
        Ok(buffer)
    }

    fn deserialize(bytes: &[u8]) -> Result<Vec<Dir<'_>>> {
        let bytes = bytes.strip_prefix(UTF8_BOM).unwrap_or(bytes);

        let mut dirs = Vec::new();
        let mut errors = Vec::new();

        for (idx, line) in bytes.split(|byte| *byte == b'\n').enumerate() {
            match Self::deserialize_line(line) {
                Ok(Some(dir)) => dirs.push(dir),
                Ok(None) => {}
                Err(e) => errors.push(format!("line {}: {e:#}", idx + 1)),
            }
        }

        if !errors.is_empty() {
            const MAX_ERRORS: usize = 8;
            let total = errors.len();
            if total > MAX_ERRORS {
                errors.truncate(MAX_ERRORS);
                errors.push(format!("... and {} more", total - MAX_ERRORS));
            }
            bail!("{}", errors.join("\n"));
        }
        Ok(dirs)
    }

    fn deserialize_line(line: &[u8]) -> Result<Option<Dir<'_>>> {
        let line = str::from_utf8(line).context("invalid UTF-8")?;
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.trim().is_empty() {
            return Ok(None);
        }

        const EXPECTED: &str = "expected: <timestamp> <rank> <path>";
        let (last_accessed, line) =
            line.trim_start().split_once(char::is_whitespace).context(EXPECTED)?;
        let (rank, path) = line.trim_start().split_once(char::is_whitespace).context(EXPECTED)?;
        let path = path.trim_start();

        let last_accessed = last_accessed
            .parse::<Epoch>()
            .with_context(|| format!("could not parse timestamp: {last_accessed}"))?;
        let rank = rank
            .parse::<Rank>()
            .with_context(|| format!("could not parse rank: {rank}"))?
            .clamp(MIN_RANK, MAX_RANK);
        if rank.is_nan() {
            bail!("could not parse rank: {rank}");
        }
        if path.is_empty() {
            bail!("{EXPECTED}");
        }
        Ok(Some(Dir { path: Cow::Borrowed(path), rank, last_accessed }))
    }

    fn deserialize_legacy(bytes: &[u8]) -> Result<Vec<Dir<'_>>> {
        // Assume a maximum size for the database. This prevents bincode from throwing
        // strange errors when it encounters invalid data.
        const MAX_SIZE: u64 = 32 << 20; // 32 MiB
        const VERSION: u32 = 3;
        let (bytes_version, bytes_dirs) =
            bytes.split_at_checked(size_of::<u32>()).context("corrupted data")?;

        let deserializer = &mut bincode::options().with_fixint_encoding().with_limit(MAX_SIZE);
        let version: u32 = deserializer.deserialize(bytes_version)?;
        if version != VERSION {
            bail!("corrupted data");
        }
        deserializer.deserialize(bytes_dirs).context("corrupted data")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add() {
        let data_dir = tempfile::tempdir().unwrap();
        let target_dir = tempfile::tempdir().unwrap();
        let path = target_dir.path().to_str().unwrap();
        let now = 946684800;

        with_config(data_dir.path(), data_dir.path(), Vec::new(), |db| {
            db.add(path, 1.0, now)?;
            db.add(path, 1.0, now)?;
            Ok(())
        })
        .unwrap();

        with_config(data_dir.path(), data_dir.path(), Vec::new(), |db| {
            assert_eq!(db.dirs().len(), 1);

            let dir = &db.dirs()[0];
            assert_eq!(dir.path, path);
            assert_eq!(dir.rank, 2.0);
            assert_eq!(dir.last_accessed, now);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn open_with_utf8_bom() {
        let data_dir = tempfile::tempdir().unwrap();
        let path = if cfg!(windows) { r"C:\foo\bar" } else { "/foo/bar" };
        let now = 946684800;

        let contents = format!("\u{FEFF}{now:010}\t0000002.00\t{path}\n");
        fs::write(data_dir.path().join("db.txt"), contents).unwrap();

        with_config(data_dir.path(), data_dir.path(), Vec::new(), |db| {
            assert_eq!(db.dirs().len(), 1);

            let dir = &db.dirs()[0];
            assert_eq!(dir.path, path);
            assert_eq!(dir.rank, 2.0);
            assert_eq!(dir.last_accessed, now);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn remove() {
        let data_dir = tempfile::tempdir().unwrap();
        let path = if cfg!(windows) { r"C:\foo\bar" } else { "/foo/bar" };
        let now = 946684800;

        with_config(data_dir.path(), data_dir.path(), Vec::new(), |db| {
            db.add_unchecked(path, 1.0, now);
            Ok(())
        })
        .unwrap();

        with_config(data_dir.path(), data_dir.path(), Vec::new(), |db| {
            assert!(db.remove(path));
            Ok(())
        })
        .unwrap();

        with_config(data_dir.path(), data_dir.path(), Vec::new(), |db| {
            assert!(db.dirs().is_empty());
            assert!(!db.remove(path));
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn age_drops_non_finite_ranks() {
        let data_dir = tempfile::tempdir().unwrap();
        let now = 946684800;

        with_config(data_dir.path(), data_dir.path(), Vec::new(), |db| {
            db.add_unchecked("/foo", 1.0, now);
            db.add_unchecked("/bar", f64::INFINITY, now);
            db.add_unchecked("/baz", f64::NAN, now);
            db.age(10000.0);

            // The finite entry survives, and it is not scaled to zero by a
            // total that a non-finite rank has poisoned.
            let dirs = db.dirs();
            assert_eq!(dirs.len(), 1);
            assert_eq!(dirs[0].path, "/foo");
            assert!((dirs[0].rank - 1.0).abs() < 0.01);
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn age_keeps_finite_ranks_whose_total_overflows() {
        let data_dir = tempfile::tempdir().unwrap();
        let now = 946684800;

        with_config(data_dir.path(), data_dir.path(), Vec::new(), |db| {
            db.add_unchecked("/a", 1.0e308, now);
            db.add_unchecked("/b", 1.0e308, now);
            db.age(10000.0);

            // Each rank is finite, but their sum is infinite. Both entries keep
            // their share of the 0.9 * max_age budget instead of being scaled
            // to zero.
            let dirs = db.dirs();
            assert_eq!(dirs.len(), 2);
            for dir in dirs {
                assert!((dir.rank - 4500.0).abs() < 1.0, "rank was {}", dir.rank);
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn age_keeps_ageing_after_non_finite_rank() {
        let data_dir = tempfile::tempdir().unwrap();
        let now = 946684800;

        with_config(data_dir.path(), data_dir.path(), Vec::new(), |db| {
            db.add_unchecked("/poison", f64::NAN, now);
            for i in 0..20 {
                db.add_unchecked(format!("/dir{i}"), 600.0, now);
            }
            db.age(10000.0);

            // Without dropping the NaN the total stays NaN, and every rank is
            // scaled to NaN instead of being aged below max_age.
            let total = db.dirs().iter().map(|dir| dir.rank).sum::<Rank>();
            assert!(total <= 10000.0, "database did not age: total is {total}");
            Ok(())
        })
        .unwrap();
    }
}
