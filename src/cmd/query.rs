use std::io::{self, Write};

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

        match config::fzf_opts() {
            Some(mut fzf_opts) => {
                if let Some(fzf_extra_opts) = config::fzf_extra_opts() {
                    fzf_opts.push(" ");
                    fzf_opts.push(fzf_extra_opts);
                }

                fzf.env("FZF_DEFAULT_OPTS", fzf_opts)
            }
            None => {
                let default_args = config::fzf_default_args();

                let args = match config::fzf_extra_opts() {
                    Some(fzf_extra_opts) => {
                        let extra_fzf_args_list: Vec<String> = fzf_extra_opts
                            .to_str()
                            .unwrap_or_default()
                            .split_whitespace()
                            .map(|arg| String::from(arg))
                            .collect();

                        vec![default_args, extra_fzf_args_list].concat()
                    }
                    None => default_args,
                };

                fzf.args(args).enable_preview()
            }
        }
        .spawn()
    }
}
