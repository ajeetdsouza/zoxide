use anyhow::{Result, bail};

use crate::cmd::{Import, ImportFrom, Run};
use crate::db;
use crate::import;

impl Run for Import {
    fn run(&self) -> Result<()> {
        db::with(|db| {
            if !self.merge && !db.dirs().is_empty() {
                bail!("current database is not empty, specify --merge to continue anyway");
            }

            match self.from {
                ImportFrom::Atuin => import::run(&import::Atuin {}, db),
                ImportFrom::Autojump => import::run(&import::Autojump {}, db),
                ImportFrom::Fasd => import::run(&import::Fasd {}, db),
                ImportFrom::Z => import::run(&import::Z {}, db),
                ImportFrom::ZLua => import::run(&import::ZLua {}, db),
                ImportFrom::ZshZ => import::run(&import::ZshZ {}, db),
            }
        })
    }
}
