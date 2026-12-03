use std::iter::Rev;
use std::ops::Range;
use std::path::Path;
use std::{fs, path};

use crate::db::{Database, Dir, Epoch};
use crate::util::{self, MONTH};

/// Yields matching directories from highest to lowest score, removing stale
/// ones.
pub fn stream<'a>(db: &mut Database<'a>, options: StreamOptions) -> impl Iterator<Item = Dir<'a>> {
    db.sort_by_score(options.now);
    let idxs = (0..db.dirs().len()).rev();
    let all_keywords_ascii = options.keywords.iter().all(|k| k.is_ascii());
    Stream { db, idxs, options, all_keywords_ascii, lowercase_buf: String::new() }
}

struct Stream<'a, 'b> {
    db: &'a mut Database<'b>,
    idxs: Rev<Range<usize>>,
    options: StreamOptions,
    all_keywords_ascii: bool,
    lowercase_buf: String,
}

impl<'b> Iterator for Stream<'_, 'b> {
    type Item = Dir<'b>;

    fn next(&mut self) -> Option<Dir<'b>> {
        while let Some(idx) = self.idxs.next() {
            if !self.filter_by_keywords_idx(idx) {
                continue;
            }

            let dir = &self.db.dirs()[idx];
            if !self.filter_by_base_dir(&dir.path) {
                continue;
            }

            if !self.filter_by_exclude(&dir.path) {
                self.db.swap_remove(idx);
                continue;
            }

            // Exists queries are slow, this should always be checked last.
            if !self.filter_by_exists(&dir.path) {
                if dir.last_accessed < self.options.ttl {
                    self.db.swap_remove(idx);
                }
                continue;
            }

            return Some(dir.clone());
        }

        None
    }
}

impl Stream<'_, '_> {
    fn filter_by_base_dir(&self, path: &str) -> bool {
        match &self.options.base_dir {
            Some(base_dir) => Path::new(path).starts_with(base_dir),
            None => true,
        }
    }

    fn filter_by_exclude(&self, path: &str) -> bool {
        !self.db.is_excluded(path)
    }

    fn filter_by_exists(&self, path: &str) -> bool {
        if !self.options.exists {
            return true;
        }

        // The logic here is reversed - if we resolve symlinks when adding entries to
        // the database, we should not return symlinks when querying from
        // the database.
        let resolver =
            if self.options.resolve_symlinks { fs::symlink_metadata } else { fs::metadata };
        resolver(path).map(|metadata| metadata.is_dir()).unwrap_or_default()
    }

    fn filter_by_keywords_idx(&mut self, idx: usize) -> bool {
        let (keywords_last, keywords) = match self.options.keywords.split_last() {
            Some(split) => split,
            None => return true,
        };

        let path = self.db.dirs()[idx].path.as_ref();
        if self.all_keywords_ascii && path.is_ascii() {
            return filter_ascii_keywords(path, keywords_last, keywords);
        }

        self.lowercase_buf.clear();
        for c in path.chars() {
            for lc in c.to_lowercase() {
                self.lowercase_buf.push(lc);
            }
        }
        filter_lowercase_keywords(&self.lowercase_buf, keywords_last, keywords)
    }

    #[cfg(test)]
    fn filter_by_keywords(&mut self, path: &str) -> bool {
        let (keywords_last, keywords) = match self.options.keywords.split_last() {
            Some(split) => split,
            None => return true,
        };

        if self.all_keywords_ascii && path.is_ascii() {
            return filter_ascii_keywords(path, keywords_last, keywords);
        }

        self.lowercase_buf.clear();
        for c in path.chars() {
            for lc in c.to_lowercase() {
                self.lowercase_buf.push(lc);
            }
        }
        filter_lowercase_keywords(&self.lowercase_buf, keywords_last, keywords)
    }
}

#[inline]
fn rfind_ascii_ci(haystack: &[u8], needle_lower: &[u8]) -> Option<usize> {
    let n = needle_lower.len();
    if n == 0 {
        return Some(haystack.len());
    }
    if n > haystack.len() {
        return None;
    }
    let last = needle_lower[n - 1];
    let prefix = &needle_lower[..n - 1];
    let mut end = haystack.len();
    while end >= n {
        if haystack[end - 1].to_ascii_lowercase() == last
            && haystack[end - n..end - 1].eq_ignore_ascii_case(prefix)
        {
            return Some(end - n);
        }
        end -= 1;
    }
    None
}

fn filter_ascii_keywords(path: &str, keywords_last: &str, keywords: &[String]) -> bool {
    let mut bytes = path.as_bytes();
    match rfind_ascii_ci(bytes, keywords_last.as_bytes()) {
        Some(idx) => {
            if path[idx + keywords_last.len()..].contains(path::is_separator) {
                return false;
            }
            bytes = &bytes[..idx];
        }
        None => return false,
    }

    for keyword in keywords.iter().rev() {
        match rfind_ascii_ci(bytes, keyword.as_bytes()) {
            Some(idx) => bytes = &bytes[..idx],
            None => return false,
        }
    }

    true
}

fn filter_lowercase_keywords(mut path: &str, keywords_last: &str, keywords: &[String]) -> bool {
    match path.rfind(keywords_last) {
        Some(idx) => {
            if path[idx + keywords_last.len()..].contains(path::is_separator) {
                return false;
            }
            path = &path[..idx];
        }
        None => return false,
    }

    for keyword in keywords.iter().rev() {
        match path.rfind(keyword) {
            Some(idx) => path = &path[..idx],
            None => return false,
        }
    }

    true
}

pub struct StreamOptions {
    /// The current time.
    now: Epoch,

    /// Only directories matching these keywords will be returned.
    keywords: Vec<String>,

    /// Directories will only be returned if they exist on the filesystem.
    exists: bool,

    /// Whether to resolve symlinks when checking if a directory exists.
    resolve_symlinks: bool,

    /// Directories that do not exist and haven't been accessed since TTL will
    /// be lazily removed.
    ttl: Epoch,

    /// Only return directories within this parent directory
    /// Does not check if the path exists
    base_dir: Option<String>,
}

impl StreamOptions {
    pub fn new(now: Epoch) -> Self {
        StreamOptions {
            now,
            keywords: Vec::new(),
            exists: false,
            resolve_symlinks: false,
            ttl: now.saturating_sub(3 * MONTH),
            base_dir: None,
        }
    }

    pub fn with_keywords<I>(mut self, keywords: I) -> Self
    where
        I: IntoIterator,
        I::Item: AsRef<str>,
    {
        self.keywords = keywords.into_iter().map(util::to_lowercase).collect();
        self
    }

    pub fn with_exists(mut self, exists: bool) -> Self {
        self.exists = exists;
        self
    }

    pub fn with_resolve_symlinks(mut self, resolve_symlinks: bool) -> Self {
        self.resolve_symlinks = resolve_symlinks;
        self
    }

    pub fn with_base_dir(mut self, base_dir: Option<String>) -> Self {
        self.base_dir = base_dir;
        self
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use rstest::rstest;

    use super::*;

    #[rstest]
    // Case normalization
    #[case(&["fOo", "bAr"], "/foo/bar", true)]
    // Last component
    #[case(&["ba"], "/foo/bar", true)]
    #[case(&["fo"], "/foo/bar", false)]
    // Slash as suffix
    #[case(&["foo/"], "/foo", false)]
    #[case(&["foo/"], "/foo/bar", true)]
    #[case(&["foo/"], "/foo/bar/baz", false)]
    #[case(&["foo", "/"], "/foo", false)]
    #[case(&["foo", "/"], "/foo/bar", true)]
    #[case(&["foo", "/"], "/foo/bar/baz", true)]
    // Split components
    #[case(&["/", "fo", "/", "ar"], "/foo/bar", true)]
    #[case(&["oo/ba"], "/foo/bar", true)]
    // Overlap
    #[case(&["foo", "o", "bar"], "/foo/bar", false)]
    #[case(&["/foo/", "/bar"], "/foo/bar", false)]
    #[case(&["/foo/", "/bar"], "/foo/baz/bar", true)]
    fn query(#[case] keywords: &[&str], #[case] path: &str, #[case] is_match: bool) {
        let db = &mut Database {
            path: PathBuf::new(),
            dirs: Vec::new(),
            dirty: false,
            exclude_dirs: Vec::new(),
        };
        let options = StreamOptions::new(0).with_keywords(keywords.iter());
        let all_keywords_ascii = options.keywords.iter().all(|k| k.is_ascii());
        let mut stream = Stream {
            db,
            idxs: (0..0).rev(),
            options,
            all_keywords_ascii,
            lowercase_buf: String::new(),
        };
        assert_eq!(is_match, stream.filter_by_keywords(path));
    }
}
