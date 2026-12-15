use std::io::{self, Write};
use std::path::{Component, Path};

use anyhow::{Context, Result};

use crate::cmd::{Query, Run};
use crate::config;
use crate::db::{self, Database, Dir, Epoch, StreamOptions};
use crate::error::BrokenPipeHandler;
use crate::util::{self, Fzf, FzfChild};

impl Run for Query {
    fn run(&self) -> Result<()> {
        db::with(|db| self.query(db))
    }
}

impl Query {
    fn query(&self, db: &mut Database<'_>) -> Result<()> {
        let now = util::current_time()?;

        let mut options = StreamOptions::new(now)
            .with_keywords(self.keywords.iter().map(|s| s.as_str()))
            .with_base_dir(self.base_dir.clone());
        if !self.all {
            options = options.with_exists(true).with_resolve_symlinks(config::resolve_symlinks());
        }
        if !self.interactive && !self.list && !self.all {
            let mut stream = db::stream(db, options).peekable();
            if stream.peek().is_some() {
                return self.query_first(stream, now);
            }
            drop(stream);

            if let Some((prefix, suffix)) = self.keywords.last().and_then(|s| s.split_once('/'))
                && !prefix.is_empty()
                && !suffix.is_empty()
                && Path::new(suffix).components().all(|c| matches!(c, Component::Normal(_)))
            {
                let keywords = self.keywords[..self.keywords.len() - 1]
                    .iter()
                    .map(String::as_str)
                    .chain(std::iter::once(prefix));
                let options = StreamOptions::new(now)
                    .with_keywords(keywords)
                    .with_base_dir(self.base_dir.clone())
                    .with_exists(true)
                    .with_resolve_symlinks(config::resolve_symlinks());
                let candidates: Vec<_> = db::stream(db, options).collect();
                for mut dir in candidates {
                    let path = Path::new(dir.path.as_ref()).join(suffix);
                    if path.is_dir()
                        && let Some(path) = path.to_str()
                        && !db.is_excluded(path)
                        && Some(path) != self.exclude.as_deref()
                    {
                        dir.path = path.to_owned().into();
                        return self.query_first(std::iter::once(dir), now);
                    }
                }
            }
            anyhow::bail!("no match found");
        }
        let stream = db::stream(db, options);

        if self.interactive {
            self.query_interactive(stream, now)
        } else if self.list {
            self.query_list(stream, now)
        } else {
            self.query_first(stream, now)
        }
    }

    fn query_interactive<'a>(
        &self,
        mut stream: impl Iterator<Item = Dir<'a>>,
        now: Epoch,
    ) -> Result<()> {
        let mut fzf = Self::get_fzf()?;
        let selection = loop {
            match stream.next() {
                Some(dir) if Some(dir.path.as_ref()) == self.exclude.as_deref() => continue,
                Some(dir) => {
                    if let Some(selection) = fzf.write(&dir, now)? {
                        break selection;
                    }
                }
                None => break fzf.wait()?,
            }
        };

        let stdout = &mut io::stdout();
        if self.score {
            write!(stdout, "{selection}").pipe_exit("stdout")?;
        } else {
            let path = selection.get(7..).context("could not read selection from fzf")?;
            write!(stdout, "{path}").pipe_exit("stdout")?;
        }
        stdout.flush().pipe_exit("stdout")
    }

    fn query_list<'a>(&self, stream: impl Iterator<Item = Dir<'a>>, now: Epoch) -> Result<()> {
        let handle = &mut io::stdout().lock();
        for dir in stream.filter(|dir| Some(dir.path.as_ref()) != self.exclude.as_deref()) {
            let dir = if self.score { dir.display().with_score(now) } else { dir.display() };
            writeln!(handle, "{dir}").pipe_exit("stdout")?;
        }
        Ok(())
    }

    fn query_first<'a>(&self, stream: impl Iterator<Item = Dir<'a>>, now: Epoch) -> Result<()> {
        let handle = &mut io::stdout();

        let mut stream = stream.peekable();
        stream.peek().context("no match found")?;
        let dir = stream
            .find(|dir| Some(dir.path.as_ref()) != self.exclude.as_deref())
            .context("you are already in the only match")?;

        let dir = if self.score { dir.display().with_score(now) } else { dir.display() };
        writeln!(handle, "{dir}").pipe_exit("stdout")
    }

    fn get_fzf() -> Result<FzfChild> {
        let mut fzf = Fzf::new()?;
        if let Some(fzf_opts) = config::fzf_opts() {
            fzf.env("FZF_DEFAULT_OPTS", fzf_opts)
        } else {
            fzf.args([
                // Search mode
                "--exact",
                // Search result
                "--no-sort",
                // Interface
                "--bind=ctrl-z:ignore,btab:up,tab:down",
                "--cycle",
                "--keep-right",
                // Layout
                "--border=sharp", // rounded edges don't display correctly on some terminals
                "--height=45%",
                "--info=inline",
                "--layout=reverse",
                // Display
                "--tabstop=1",
                // Scripting
                "--exit-0",
            ])
            .enable_preview()
        }
        .spawn()
    }
}
